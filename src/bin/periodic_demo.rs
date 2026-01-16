//! Periodic/Recurring Job Demo
//!
//! Demonstrates self-rescheduling jobs using JobCompletion::RescheduleIn.
//! The job runs every 2 seconds and prints a heartbeat message.

use async_trait::async_trait;
use chrono::Local;
use job::*;
use jobs_playground::pg_con_from_env;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
struct HeartbeatConfig {
    service_name: String,
}

struct HeartbeatInitializer;

impl JobInitializer for HeartbeatInitializer {
    type Config = HeartbeatConfig;

    fn job_type(&self) -> JobType {
        JobType::new("heartbeat")
    }

    fn init(
        &self,
        job: &Job,
        _spawner: JobSpawner<Self::Config>,
    ) -> Result<Box<dyn JobRunner>, Box<dyn std::error::Error>> {
        let config: HeartbeatConfig = job.config()?;
        Ok(Box::new(HeartbeatRunner { config }))
    }
}

struct HeartbeatRunner {
    config: HeartbeatConfig,
}

#[async_trait]
impl JobRunner for HeartbeatRunner {
    async fn run(
        &self,
        current_job: CurrentJob,
    ) -> Result<JobCompletion, Box<dyn std::error::Error>> {
        let timestamp = Local::now().format("%H:%M:%S%.3f");
        let attempt = current_job.attempt();

        println!(
            "[{}] HEARTBEAT from '{}' (execution #{})",
            timestamp, self.config.service_name, attempt
        );

        // Reschedule to run again in 2 seconds
        Ok(JobCompletion::RescheduleIn(Duration::from_secs(2)))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Periodic/Recurring Job Demo ===\n");
    println!("This demo shows a heartbeat job that reschedules itself every 2 seconds.");
    println!("Watch for heartbeat messages below. Press Ctrl+C to stop.\n");

    let config = JobSvcConfig::builder()
        .pg_con(&pg_con_from_env())
        .build()
        .expect("Could not build JobSvcConfig");

    let mut jobs = Jobs::init(config).await?;
    let spawner = jobs.add_initializer(HeartbeatInitializer);
    jobs.start_poll().await?;

    // Spawn the heartbeat job
    let job_config = HeartbeatConfig {
        service_name: "MyService".to_string(),
    };
    spawner.spawn(JobId::new(), job_config).await?;

    println!("Heartbeat job started! Running for 30 seconds...\n");

    // Run for 30 seconds to show several heartbeats
    tokio::time::sleep(Duration::from_secs(30)).await;

    jobs.shutdown().await?;
    println!("\n=== Demo Complete ===");
    Ok(())
}
