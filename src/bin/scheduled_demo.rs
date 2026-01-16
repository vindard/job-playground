//! Scheduled Future Job Demo
//!
//! Demonstrates spawn_at() for scheduling jobs to run at a specific time.
//! Schedules a job to run 10 seconds in the future.

use async_trait::async_trait;
use chrono::{Local, Utc};
use job::*;
use jobs_playground::pg_con_from_env;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Serialize, Deserialize)]
struct ScheduledTaskConfig {
    task_name: String,
    scheduled_at: String,
}

struct ScheduledTaskInitializer;

impl JobInitializer for ScheduledTaskInitializer {
    type Config = ScheduledTaskConfig;

    fn job_type(&self) -> JobType {
        JobType::new("scheduled_task")
    }

    fn init(
        &self,
        job: &Job,
        _spawner: JobSpawner<Self::Config>,
    ) -> Result<Box<dyn JobRunner>, Box<dyn std::error::Error>> {
        let config: ScheduledTaskConfig = job.config()?;
        Ok(Box::new(ScheduledTaskRunner { config }))
    }
}

struct ScheduledTaskRunner {
    config: ScheduledTaskConfig,
}

#[async_trait]
impl JobRunner for ScheduledTaskRunner {
    async fn run(
        &self,
        _current_job: CurrentJob,
    ) -> Result<JobCompletion, Box<dyn std::error::Error>> {
        let execution_time = Local::now().format("%H:%M:%S%.3f");

        println!("==========================================");
        println!("SCHEDULED JOB EXECUTING!");
        println!("------------------------------------------");
        println!("Task:         {}", self.config.task_name);
        println!("Scheduled at: {}", self.config.scheduled_at);
        println!("Executed at:  {}", execution_time);
        println!("==========================================");

        Ok(JobCompletion::Complete)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Scheduled Future Job Demo ===\n");
    println!("This demo shows spawn_at() for scheduling jobs in the future.");
    println!("A job will be scheduled to run 10 seconds from now.\n");

    let config = JobSvcConfig::builder()
        .pg_con(&pg_con_from_env())
        .build()
        .expect("Could not build JobSvcConfig");

    let mut jobs = Jobs::init(config).await?;
    let spawner = jobs.add_initializer(ScheduledTaskInitializer);
    jobs.start_poll().await?;

    // Schedule a job 10 seconds in the future
    let now = Local::now();
    let scheduled_time_utc = Utc::now() + chrono::Duration::seconds(10);
    let scheduled_at_str = now
        .checked_add_signed(chrono::Duration::seconds(10))
        .unwrap()
        .format("%H:%M:%S%.3f")
        .to_string();

    println!("Current time:   {}", now.format("%H:%M:%S%.3f"));
    println!("Scheduled for:  {}", scheduled_at_str);
    println!("\nWaiting for scheduled execution...\n");

    let job_config = ScheduledTaskConfig {
        task_name: "GenerateReport".to_string(),
        scheduled_at: scheduled_at_str,
    };

    spawner
        .spawn_at(JobId::new(), job_config, scheduled_time_utc)
        .await?;

    // Countdown while waiting
    for i in (1..=10).rev() {
        println!("  {} seconds remaining...", i);
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    println!();

    // Give a bit more time for execution
    tokio::time::sleep(Duration::from_secs(2)).await;

    jobs.shutdown().await?;
    println!("\n=== Demo Complete ===");
    Ok(())
}
