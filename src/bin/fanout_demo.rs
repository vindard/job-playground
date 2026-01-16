//! Job Chaining / Fan-Out Demo
//!
//! Demonstrates jobs spawning other jobs for parallel processing.
//! A parent job receives a list of items and spawns a child job for each.

use async_trait::async_trait;
use chrono::Local;
use job::*;
use jobs_playground::pg_con_from_env;
use serde::{Deserialize, Serialize};
use std::time::Duration;

// Parent job that fans out to child jobs
#[derive(Debug, Serialize, Deserialize)]
struct BatchProcessorConfig {
    items: Vec<String>,
}

struct BatchProcessorInitializer {
    child_spawner: JobSpawner<ProcessItemConfig>,
}

impl JobInitializer for BatchProcessorInitializer {
    type Config = BatchProcessorConfig;

    fn job_type(&self) -> JobType {
        JobType::new("batch_processor")
    }

    fn init(
        &self,
        job: &Job,
        _spawner: JobSpawner<Self::Config>,
    ) -> Result<Box<dyn JobRunner>, Box<dyn std::error::Error>> {
        let config: BatchProcessorConfig = job.config()?;
        Ok(Box::new(BatchProcessorRunner {
            config,
            child_spawner: self.child_spawner.clone(),
        }))
    }
}

struct BatchProcessorRunner {
    config: BatchProcessorConfig,
    child_spawner: JobSpawner<ProcessItemConfig>,
}

#[async_trait]
impl JobRunner for BatchProcessorRunner {
    async fn run(
        &self,
        _current_job: CurrentJob,
    ) -> Result<JobCompletion, Box<dyn std::error::Error>> {
        let timestamp = Local::now().format("%H:%M:%S%.3f");

        println!(
            "[{}] PARENT: Received batch of {} items to process",
            timestamp,
            self.config.items.len()
        );

        // Fan out: spawn a child job for each item
        for (index, item) in self.config.items.iter().enumerate() {
            let child_config = ProcessItemConfig {
                item: item.clone(),
                index,
            };

            self.child_spawner
                .spawn(JobId::new(), child_config)
                .await?;

            println!("[{}] PARENT: Spawned child job for item '{}'", timestamp, item);
        }

        println!(
            "[{}] PARENT: All {} child jobs spawned!",
            timestamp,
            self.config.items.len()
        );

        Ok(JobCompletion::Complete)
    }
}

// Child job that processes individual items
#[derive(Debug, Clone, Serialize, Deserialize)]
struct ProcessItemConfig {
    item: String,
    index: usize,
}

struct ProcessItemInitializer;

impl JobInitializer for ProcessItemInitializer {
    type Config = ProcessItemConfig;

    fn job_type(&self) -> JobType {
        JobType::new("process_item")
    }

    fn init(
        &self,
        job: &Job,
        _spawner: JobSpawner<Self::Config>,
    ) -> Result<Box<dyn JobRunner>, Box<dyn std::error::Error>> {
        let config: ProcessItemConfig = job.config()?;
        Ok(Box::new(ProcessItemRunner { config }))
    }
}

struct ProcessItemRunner {
    config: ProcessItemConfig,
}

#[async_trait]
impl JobRunner for ProcessItemRunner {
    async fn run(
        &self,
        _current_job: CurrentJob,
    ) -> Result<JobCompletion, Box<dyn std::error::Error>> {
        let timestamp = Local::now().format("%H:%M:%S%.3f");

        println!(
            "[{}]   CHILD[{}]: Processing item '{}'...",
            timestamp, self.config.index, self.config.item
        );

        // Simulate processing time (varies by item)
        let process_time = 500 + (self.config.index * 200) as u64;
        tokio::time::sleep(Duration::from_millis(process_time)).await;

        println!(
            "[{}]   CHILD[{}]: Finished processing '{}'",
            timestamp, self.config.index, self.config.item
        );

        Ok(JobCompletion::Complete)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Job Chaining / Fan-Out Demo ===\n");
    println!("This demo shows a parent job spawning child jobs for parallel processing.");
    println!("The parent receives a batch of items and creates a job for each.\n");

    let config = JobSvcConfig::builder()
        .pg_con(&pg_con_from_env())
        .build()
        .expect("Could not build JobSvcConfig");

    let mut jobs = Jobs::init(config).await?;

    // Register the child initializer first to get its spawner
    let child_spawner = jobs.add_initializer(ProcessItemInitializer);

    // Register the parent initializer with access to child spawner
    let parent_spawner = jobs.add_initializer(BatchProcessorInitializer { child_spawner });

    jobs.start_poll().await?;

    // Spawn the parent job with a batch of items
    let batch_config = BatchProcessorConfig {
        items: vec![
            "apple".to_string(),
            "banana".to_string(),
            "cherry".to_string(),
            "date".to_string(),
            "elderberry".to_string(),
        ],
    };

    parent_spawner.spawn(JobId::new(), batch_config).await?;

    println!("Parent job spawned! Watching for fan-out...\n");

    // Wait for all jobs to complete
    tokio::time::sleep(Duration::from_secs(10)).await;

    jobs.shutdown().await?;
    println!("\n=== Demo Complete ===");
    Ok(())
}
