use async_trait::async_trait;
use job::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct HelloWorldConfig {
    message: String,
}

struct HelloWorldInitializer;

impl JobInitializer for HelloWorldInitializer {
    type Config = HelloWorldConfig;

    fn job_type(&self) -> JobType {
        JobType::new("hello_world")
    }

    fn init(
        &self,
        job: &Job,
        _spawner: JobSpawner<Self::Config>,
    ) -> Result<Box<dyn JobRunner>, Box<dyn std::error::Error>> {
        let config: HelloWorldConfig = job.config()?;
        Ok(Box::new(HelloWorldRunner { config }))
    }
}

struct HelloWorldRunner {
    config: HelloWorldConfig,
}

#[async_trait]
impl JobRunner for HelloWorldRunner {
    async fn run(
        &self,
        _current_job: CurrentJob,
    ) -> Result<JobCompletion, Box<dyn std::error::Error>> {
        println!("Hello, World! Message: {}", self.config.message);
        Ok(JobCompletion::Complete)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = JobSvcConfig::builder()
        .pg_con("postgresql://postgres:password@localhost/jobs_playground")
        .build()
        .expect("Could not build JobSvcConfig");

    let mut jobs = Jobs::init(config).await?;
    let spawner = jobs.add_initializer(HelloWorldInitializer);
    jobs.start_poll().await?;

    let job_config = HelloWorldConfig {
        message: "This is my first job!".to_string(),
    };
    spawner.spawn(JobId::new(), job_config).await?;

    // Give the job time to run
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    jobs.shutdown().await?;
    Ok(())
}
