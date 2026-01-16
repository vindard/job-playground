//! Unique Job Demo
//!
//! Demonstrates spawn_unique() for singleton patterns.
//! Only one instance of the job type can exist at a time.

use async_trait::async_trait;
use chrono::Local;
use job::*;
use jobs_playground::pg_con_from_env;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
struct SyncAllAccountsConfig {
    source: String,
}

struct SyncAllAccountsInitializer;

impl JobInitializer for SyncAllAccountsInitializer {
    type Config = SyncAllAccountsConfig;

    fn job_type(&self) -> JobType {
        JobType::new("sync_all_accounts")
    }

    fn init(
        &self,
        job: &Job,
        _spawner: JobSpawner<Self::Config>,
    ) -> Result<Box<dyn JobRunner>, Box<dyn std::error::Error>> {
        let config: SyncAllAccountsConfig = job.config()?;
        Ok(Box::new(SyncAllAccountsRunner { config }))
    }
}

struct SyncAllAccountsRunner {
    config: SyncAllAccountsConfig,
}

#[async_trait]
impl JobRunner for SyncAllAccountsRunner {
    async fn run(
        &self,
        _current_job: CurrentJob,
    ) -> Result<JobCompletion, Box<dyn std::error::Error>> {
        let timestamp = Local::now().format("%H:%M:%S%.3f");

        println!(
            "[{}] Starting account sync from '{}'...",
            timestamp, self.config.source
        );

        // Simulate long-running sync operation
        for i in 1..=5 {
            tokio::time::sleep(Duration::from_secs(1)).await;
            println!("[{}] Syncing... {}% complete", timestamp, i * 20);
        }

        println!(
            "[{}] Account sync from '{}' COMPLETE!",
            timestamp, self.config.source
        );
        Ok(JobCompletion::Complete)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Unique Job Demo ===\n");
    println!("This demo shows how spawn_unique() ensures only one job instance exists.");
    println!("The spawner is consumed after spawn_unique(), preventing duplicate spawns.\n");

    let config = JobSvcConfig::builder()
        .pg_con(&pg_con_from_env())
        .build()
        .expect("Could not build JobSvcConfig");

    let mut jobs = Jobs::init(config).await?;
    let spawner = jobs.add_initializer(SyncAllAccountsInitializer);
    jobs.start_poll().await?;

    // spawn_unique consumes the spawner - only one job can ever be created
    let job_config = SyncAllAccountsConfig {
        source: "trigger-1".to_string(),
    };

    println!("Calling spawn_unique() - this consumes the spawner...");
    spawner.spawn_unique(JobId::new(), job_config).await?;
    println!("Job spawned! The spawner is now consumed - no more jobs can be spawned.\n");

    println!("If you run this demo again while the job is still in the database,");
    println!("spawn_unique() will silently succeed without creating a duplicate.\n");

    println!("Waiting for job completion...\n");

    // Wait for the job to complete
    tokio::time::sleep(Duration::from_secs(10)).await;

    jobs.shutdown().await?;
    println!("\n=== Demo Complete ===");
    Ok(())
}
