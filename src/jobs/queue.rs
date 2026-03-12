use crate::jobs::job::AnalysisJobPayload;
use anyhow::Result;
use async_trait::async_trait;
use redis::aio::ConnectionManager;
use redis::AsyncCommands;
use tokio::time::Duration;
use tracing::info;

const ANALYSIS_QUEUE: &str = "analysis_jobs";

#[async_trait]
pub trait JobQueue: Send + Sync {
    async fn enqueue(&self, job: &AnalysisJobPayload) -> Result<()>;
    async fn dequeue(&self, timeout: Duration) -> Result<Option<AnalysisJobPayload>>;
}

#[derive(Clone)]
pub struct RedisJobQueue {
    connection: ConnectionManager,
}

impl RedisJobQueue {
    pub async fn new(redis_url: &str) -> Result<Self> {
        let client = redis::Client::open(redis_url)?;
        let connection = client.get_connection_manager().await?;
        Ok(Self { connection })
    }
}

#[async_trait]
impl JobQueue for RedisJobQueue {
    async fn enqueue(&self, job: &AnalysisJobPayload) -> Result<()> {
        let mut connection = self.connection.clone();
        let payload = serde_json::to_string(job)?;
        let _: usize = connection.rpush(ANALYSIS_QUEUE, payload).await?;
        info!(job_id = %job.job_id, "enqueued analysis job");
        Ok(())
    }

    async fn dequeue(&self, timeout: Duration) -> Result<Option<AnalysisJobPayload>> {
        let mut connection = self.connection.clone();
        let result: Option<[String; 2]> = connection
            .blpop(ANALYSIS_QUEUE, timeout.as_secs_f64())
            .await?;

        match result {
            Some([_, payload]) => Ok(Some(serde_json::from_str(&payload)?)),
            None => Ok(None),
        }
    }
}
