use crate::ai::claude_client::AiClient;
use crate::ai::prompt_builder::build_prompt_input;
use crate::db::models::JobStatus;
use crate::db::queries::{store_credit_results, update_job_status};
use crate::entities::canonical::NormalizedDataset;
use crate::ingestion::csv_loader::CsvLoader;
use crate::ingestion::normalizer::Normalizer;
use crate::jobs::job::AnalysisJobPayload;
use crate::jobs::queue::JobQueue;
use anyhow::{Context, Result};
use sqlx::PgPool;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::time::{sleep, Duration};
use tracing::{error, info};

pub struct WorkerService<Q, A>
where
    Q: JobQueue,
    A: AiClient,
{
    pub queue: Arc<Q>,
    pub db_pool: PgPool,
    pub ai_client: Arc<A>,
    pub concurrency: usize,
}

impl<Q, A> Clone for WorkerService<Q, A>
where
    Q: JobQueue,
    A: AiClient,
{
    fn clone(&self) -> Self {
        Self {
            queue: self.queue.clone(),
            db_pool: self.db_pool.clone(),
            ai_client: self.ai_client.clone(),
            concurrency: self.concurrency,
        }
    }
}

impl<Q, A> WorkerService<Q, A>
where
    Q: JobQueue + 'static,
    A: AiClient + 'static,
{
    pub async fn run(self) -> Result<()> {
        let semaphore = Arc::new(Semaphore::new(self.concurrency));

        loop {
            let Some(job) = self.queue.dequeue(Duration::from_secs(5)).await? else {
                continue;
            };

            let permit = semaphore.clone().acquire_owned().await?;
            let worker = self.clone();

            tokio::spawn(async move {
                let _permit = permit;
                if let Err(error) = worker.process_job(job).await {
                    error!(error = %error, "worker failed to process job");
                }
            });
        }
    }

    pub async fn process_job(&self, mut job: AnalysisJobPayload) -> Result<()> {
        info!(job_id = %job.job_id, company_id = %job.company_id, "processing job");
        update_job_status(
            &self.db_pool,
            job.job_id,
            JobStatus::Processing,
            job.attempts,
            None,
        )
        .await?;

        let result = self.execute_job(&job).await;
        match result {
            Ok(response) => {
                store_credit_results(&self.db_pool, job.job_id, &job.company_id, &response).await?;
                update_job_status(
                    &self.db_pool,
                    job.job_id,
                    JobStatus::Completed,
                    job.attempts,
                    None,
                )
                .await?;
                info!(job_id = %job.job_id, "job completed");
            }
            Err(error) => {
                error!(job_id = %job.job_id, error = %error, "job execution failed");
                job.attempts += 1;

                if job.attempts < 3 {
                    update_job_status(
                        &self.db_pool,
                        job.job_id,
                        JobStatus::Pending,
                        job.attempts,
                        Some(&error.to_string()),
                    )
                    .await?;
                    sleep(Duration::from_secs(2)).await;
                    self.queue.enqueue(&job).await?;
                } else {
                    update_job_status(
                        &self.db_pool,
                        job.job_id,
                        JobStatus::Failed,
                        job.attempts,
                        Some(&error.to_string()),
                    )
                    .await?;
                }
            }
        }

        Ok(())
    }

    async fn execute_job(
        &self,
        job: &AnalysisJobPayload,
    ) -> Result<crate::ai::response_parser::ClaudeCreditResponse> {
        let dataset = if let Some(path) = &job.normalized_payload_path {
            let json = tokio::fs::read_to_string(path).await?;
            serde_json::from_str::<NormalizedDataset>(&json)?
        } else {
            let mut paths = Vec::new();
            if let Some(path) = &job.payroll_path {
                paths.push(path.as_str());
            }
            if let Some(path) = &job.expenses_path {
                paths.push(path.as_str());
            }

            anyhow::ensure!(!paths.is_empty(), "job must have at least one input path");

            let path_refs = paths.iter().map(|path| Path::new(path)).collect::<Vec<_>>();
            let rows = CsvLoader::load_many(&path_refs)?;
            Normalizer::normalize(&rows)
        };

        let prompt_input =
            build_prompt_input(&job.company_name, &dataset, dataset.industry.as_deref());
        self.ai_client
            .analyze(&prompt_input)
            .await
            .with_context(|| format!("Claude analysis failed for job {}", job.job_id))
    }
}
