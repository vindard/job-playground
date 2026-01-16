//! Stateful Job with Checkpointing Demo
//!
//! Demonstrates execution_state for long-running jobs that checkpoint progress.
//! The job processes items in batches and can resume from where it left off.

use async_trait::async_trait;
use chrono::Local;
use job::*;
use jobs_playground::pg_con_from_env;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
struct DataMigrationConfig {
    total_records: usize,
    batch_size: usize,
}

#[derive(Debug, Serialize, Deserialize, Default)]
struct MigrationProgress {
    processed_count: usize,
    last_batch_id: usize,
}

struct DataMigrationInitializer;

impl JobInitializer for DataMigrationInitializer {
    type Config = DataMigrationConfig;

    fn job_type(&self) -> JobType {
        JobType::new("data_migration")
    }

    fn init(
        &self,
        job: &Job,
        _spawner: JobSpawner<Self::Config>,
    ) -> Result<Box<dyn JobRunner>, Box<dyn std::error::Error>> {
        let config: DataMigrationConfig = job.config()?;
        Ok(Box::new(DataMigrationRunner { config }))
    }
}

struct DataMigrationRunner {
    config: DataMigrationConfig,
}

#[async_trait]
impl JobRunner for DataMigrationRunner {
    async fn run(
        &self,
        mut current_job: CurrentJob,
    ) -> Result<JobCompletion, Box<dyn std::error::Error>> {
        let timestamp = Local::now().format("%H:%M:%S%.3f");

        // Load previous progress from execution state, or start fresh
        let mut progress: MigrationProgress = current_job
            .execution_state::<MigrationProgress>()
            .ok()
            .flatten()
            .unwrap_or_default();

        if progress.processed_count > 0 {
            println!(
                "[{}] RESUMING migration from checkpoint: {} records already processed",
                timestamp, progress.processed_count
            );
        } else {
            println!(
                "[{}] STARTING new migration of {} records (batch size: {})",
                timestamp, self.config.total_records, self.config.batch_size
            );
        }

        // Process remaining records in batches
        while progress.processed_count < self.config.total_records {
            let batch_start = progress.processed_count;
            let batch_end =
                (batch_start + self.config.batch_size).min(self.config.total_records);
            let batch_id = progress.last_batch_id + 1;

            println!(
                "[{}] Processing batch #{}: records {}-{} of {}",
                timestamp,
                batch_id,
                batch_start + 1,
                batch_end,
                self.config.total_records
            );

            // Simulate batch processing
            tokio::time::sleep(Duration::from_millis(500)).await;

            // Update progress
            progress.processed_count = batch_end;
            progress.last_batch_id = batch_id;

            // Checkpoint: save progress to execution state
            current_job.update_execution_state(&progress).await?;

            let percentage = (progress.processed_count * 100) / self.config.total_records;
            println!(
                "[{}]   Checkpoint saved: {}% complete ({} records)",
                timestamp, percentage, progress.processed_count
            );

            // Simulate potential interruption on batch 3
            // (In real usage, the job might crash or be killed)
            if batch_id == 3 && current_job.attempt() == 1 {
                println!(
                    "[{}] SIMULATING CRASH! (Job will be retried and resume from checkpoint)",
                    timestamp
                );
                return Err("Simulated crash during migration".into());
            }
        }

        println!(
            "[{}] Migration COMPLETE! Processed {} records in {} batches",
            timestamp, progress.processed_count, progress.last_batch_id
        );

        Ok(JobCompletion::Complete)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Stateful Job with Checkpointing Demo ===\n");
    println!("This demo shows execution_state for checkpointing long-running jobs.");
    println!("The job will process 10 records in batches of 2, saving progress after each batch.");
    println!("A simulated crash after batch 3 demonstrates resume from checkpoint.\n");

    let config = JobSvcConfig::builder()
        .pg_con(&pg_con_from_env())
        .build()
        .expect("Could not build JobSvcConfig");

    let mut jobs = Jobs::init(config).await?;
    let spawner = jobs.add_initializer(DataMigrationInitializer);
    jobs.start_poll().await?;

    // Spawn a data migration job
    let job_config = DataMigrationConfig {
        total_records: 10,
        batch_size: 2,
    };
    spawner.spawn(JobId::new(), job_config).await?;

    println!("Migration job spawned! Watching for progress and checkpoint...\n");

    // Wait for job to complete (including retry after simulated crash)
    tokio::time::sleep(Duration::from_secs(15)).await;

    jobs.shutdown().await?;
    println!("\n=== Demo Complete ===");
    Ok(())
}
