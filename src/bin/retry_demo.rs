//! Retry with Backoff Demo
//!
//! Demonstrates automatic retry with exponential backoff.
//! The job fails randomly ~50% of the time and retries up to 5 times.

use async_trait::async_trait;
use chrono::Local;
use job::*;
use jobs_playground::pg_con_from_env;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
struct FlakyJobConfig {
    task_name: String,
}

struct FlakyJobInitializer;

impl JobInitializer for FlakyJobInitializer {
    type Config = FlakyJobConfig;

    fn job_type(&self) -> JobType {
        JobType::new("flaky_job")
    }

    fn retry_on_error_settings(&self) -> RetrySettings {
        RetrySettings {
            n_attempts: Some(5),
            n_warn_attempts: Some(3),
            min_backoff: Duration::from_secs(1),
            max_backoff: Duration::from_secs(10),
            backoff_jitter_pct: 20,
            attempt_reset_after_backoff_multiples: 3,
        }
    }

    fn init(
        &self,
        job: &Job,
        _spawner: JobSpawner<Self::Config>,
    ) -> Result<Box<dyn JobRunner>, Box<dyn std::error::Error>> {
        let config: FlakyJobConfig = job.config()?;
        Ok(Box::new(FlakyJobRunner { config }))
    }
}

struct FlakyJobRunner {
    config: FlakyJobConfig,
}

#[async_trait]
impl JobRunner for FlakyJobRunner {
    async fn run(
        &self,
        current_job: CurrentJob,
    ) -> Result<JobCompletion, Box<dyn std::error::Error>> {
        let attempt = current_job.attempt();
        let timestamp = Local::now().format("%H:%M:%S%.3f");

        println!(
            "[{}] Task '{}' - Attempt {}/5",
            timestamp, self.config.task_name, attempt
        );

        // Simulate work
        tokio::time::sleep(Duration::from_millis(100)).await;

        // Fail randomly ~50% of the time (but succeed on 5th attempt)
        let should_fail = attempt < 5 && rand::thread_rng().gen_bool(0.5);

        if should_fail {
            println!(
                "[{}] Task '{}' - FAILED! Will retry with backoff...",
                timestamp, self.config.task_name
            );
            Err("Simulated random failure".into())
        } else {
            println!(
                "[{}] Task '{}' - SUCCESS on attempt {}!",
                timestamp, self.config.task_name, attempt
            );
            Ok(JobCompletion::Complete)
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Retry with Backoff Demo ===\n");
    println!("This demo shows a job that fails randomly ~50% of the time.");
    println!("It will retry up to 5 times with exponential backoff.\n");

    let config = JobSvcConfig::builder()
        .pg_con(&pg_con_from_env())
        .build()
        .expect("Could not build JobSvcConfig");

    let mut jobs = Jobs::init(config).await?;
    let spawner = jobs.add_initializer(FlakyJobInitializer);
    jobs.start_poll().await?;

    // Spawn a flaky job
    let job_config = FlakyJobConfig {
        task_name: "ProcessData".to_string(),
    };
    spawner.spawn(JobId::new(), job_config).await?;

    println!("Job spawned! Watching for retries...\n");

    // Give enough time for retries (max ~30 seconds with backoff)
    tokio::time::sleep(Duration::from_secs(30)).await;

    jobs.shutdown().await?;
    println!("\n=== Demo Complete ===");
    Ok(())
}
