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

fn pg_con_from_env() -> String {
    let pg_user = std::env::var("POSTGRES_USER").unwrap_or_else(|_| "postgres".to_string());
    let pg_password = std::env::var("POSTGRES_PASSWORD").unwrap_or_else(|_| "password".to_string());
    let pg_host = std::env::var("POSTGRES_HOST").unwrap_or_else(|_| "localhost".to_string());
    let pg_port = std::env::var("POSTGRES_PORT").unwrap_or_else(|_| "5432".to_string());
    let pg_db = std::env::var("POSTGRES_DB").unwrap_or_else(|_| "jobs_playground".to_string());

    format!("postgresql://{pg_user}:{pg_password}@{pg_host}:{pg_port}/{pg_db}")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = JobSvcConfig::builder()
        .pg_con(&pg_con_from_env())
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
