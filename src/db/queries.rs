use crate::ai::response_parser::ClaudeCreditResponse;
use crate::db::models::{AnalysisJobRecord, CreditResultRecord, JobStatus, JobWithResults};
use crate::jobs::job::AnalysisJobPayload;
use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;

pub async fn run_migrations(pool: &PgPool) -> Result<()> {
    sqlx::migrate!("./migrations").run(pool).await?;
    Ok(())
}

pub async fn upsert_company(pool: &PgPool, company_id: &str, company_name: &str) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO companies (company_id, company_name)
        VALUES ($1, $2)
        ON CONFLICT (company_id)
        DO UPDATE SET company_name = EXCLUDED.company_name
        "#,
    )
    .bind(company_id)
    .bind(company_name)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn insert_analysis_job(pool: &PgPool, job: &AnalysisJobPayload) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO analysis_jobs (
            job_id, company_id, company_name, payroll_path, expenses_path,
            normalized_payload_path, status, attempts
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(job.job_id)
    .bind(&job.company_id)
    .bind(&job.company_name)
    .bind(job.payroll_path.as_deref())
    .bind(job.expenses_path.as_deref())
    .bind(job.normalized_payload_path.as_deref())
    .bind(job.status.as_str())
    .bind(job.attempts)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn update_job_status(
    pool: &PgPool,
    job_id: Uuid,
    status: JobStatus,
    attempts: i32,
    error_message: Option<&str>,
) -> Result<()> {
    sqlx::query(
        r#"
        UPDATE analysis_jobs
        SET status = $2, attempts = $3, error_message = $4, updated_at = NOW()
        WHERE job_id = $1
        "#,
    )
    .bind(job_id)
    .bind(status.as_str())
    .bind(attempts)
    .bind(error_message)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn store_credit_results(
    pool: &PgPool,
    job_id: Uuid,
    company_id: &str,
    response: &ClaudeCreditResponse,
) -> Result<()> {
    let mut tx = pool.begin().await?;

    sqlx::query("DELETE FROM credit_results WHERE job_id = $1")
        .bind(job_id)
        .execute(&mut *tx)
        .await?;

    for credit in &response.credits {
        sqlx::query(
            r#"
            INSERT INTO credit_results (
                job_id, company_id, credit_name, confidence, estimated_value, reasoning
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(job_id)
        .bind(company_id)
        .bind(&credit.name)
        .bind(credit.confidence)
        .bind(credit.estimated_value)
        .bind(&credit.reasoning)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}

pub async fn fetch_job(pool: &PgPool, job_id: Uuid) -> Result<Option<AnalysisJobRecord>> {
    let job = sqlx::query_as::<_, AnalysisJobRecord>(
        r#"
        SELECT job_id, company_id, company_name, payroll_path, expenses_path,
               normalized_payload_path, status, attempts, error_message, created_at, updated_at
        FROM analysis_jobs
        WHERE job_id = $1
        "#,
    )
    .bind(job_id)
    .fetch_optional(pool)
    .await?;

    Ok(job)
}

pub async fn fetch_credit_results(pool: &PgPool, job_id: Uuid) -> Result<Vec<CreditResultRecord>> {
    let rows = sqlx::query_as::<_, CreditResultRecord>(
        r#"
        SELECT id, job_id, company_id, credit_name, confidence, estimated_value, reasoning, created_at
        FROM credit_results
        WHERE job_id = $1
        ORDER BY id ASC
        "#,
    )
    .bind(job_id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn fetch_job_with_results(pool: &PgPool, job_id: Uuid) -> Result<Option<JobWithResults>> {
    let Some(job) = fetch_job(pool, job_id).await? else {
        return Ok(None);
    };

    let credits = fetch_credit_results(pool, job_id).await?;
    Ok(Some(JobWithResults { job, credits }))
}
