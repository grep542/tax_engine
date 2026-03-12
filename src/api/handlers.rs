use crate::db::models::JobStatus;
use crate::db::queries::{fetch_job_with_results, insert_analysis_job, upsert_company};
use crate::entities::canonical::NormalizedDataset;
use crate::jobs::job::AnalysisJobPayload;
use crate::jobs::queue::JobQueue;
use crate::storage::FileStorage;
use axum::extract::{Multipart, Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::sync::Arc;
use tracing::{error, info};
use uuid::Uuid;

pub struct AppState<Q, S>
where
    Q: JobQueue,
    S: FileStorage,
{
    pub db_pool: PgPool,
    pub job_queue: Arc<Q>,
    pub file_storage: Arc<S>,
}

impl<Q, S> Clone for AppState<Q, S>
where
    Q: JobQueue,
    S: FileStorage,
{
    fn clone(&self) -> Self {
        Self {
            db_pool: self.db_pool.clone(),
            job_queue: self.job_queue.clone(),
            file_storage: self.file_storage.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct AnalyzeJsonRequest {
    pub company_id: String,
    pub company_name: String,
    pub dataset: NormalizedDataset,
}

#[derive(Debug, Serialize)]
pub struct JobCreatedResponse {
    pub job_id: Uuid,
    pub company_id: String,
    pub status: &'static str,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

pub async fn analyze_json<Q, S>(
    State(state): State<AppState<Q, S>>,
    Json(request): Json<AnalyzeJsonRequest>,
) -> Result<(StatusCode, Json<JobCreatedResponse>), (StatusCode, Json<ErrorResponse>)>
where
    Q: JobQueue,
    S: FileStorage,
{
    let job_id = Uuid::new_v4();
    let normalized_path = state
        .file_storage
        .store(
            &request.company_id,
            &format!("{job_id}_normalized.json"),
            serde_json::to_vec_pretty(&request.dataset).map_err(internal_error)?,
        )
        .await
        .map_err(internal_error)?;

    upsert_company(&state.db_pool, &request.company_id, &request.company_name)
        .await
        .map_err(internal_error)?;

    let job = AnalysisJobPayload {
        job_id,
        company_id: request.company_id.clone(),
        company_name: request.company_name.clone(),
        payroll_path: None,
        expenses_path: None,
        normalized_payload_path: Some(normalized_path.to_string_lossy().into_owned()),
        status: JobStatus::Pending,
        attempts: 0,
    };

    insert_analysis_job(&state.db_pool, &job)
        .await
        .map_err(internal_error)?;
    state
        .job_queue
        .enqueue(&job)
        .await
        .map_err(internal_error)?;
    info!(job_id = %job_id, company_id = %request.company_id, "created job from json payload");

    Ok((
        StatusCode::ACCEPTED,
        Json(JobCreatedResponse {
            job_id,
            company_id: request.company_id,
            status: JobStatus::Pending.as_str(),
        }),
    ))
}

pub async fn upload_csvs<Q, S>(
    State(state): State<AppState<Q, S>>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<JobCreatedResponse>), (StatusCode, Json<ErrorResponse>)>
where
    Q: JobQueue,
    S: FileStorage,
{
    let mut company_id = None;
    let mut company_name = None;
    let mut payroll_path = None;
    let mut expenses_path = None;

    while let Some(field) = multipart.next_field().await.map_err(internal_error)? {
        let field_name = field.name().unwrap_or_default().to_string();
        match field_name.as_str() {
            "company_id" => {
                company_id = Some(
                    field
                        .text()
                        .await
                        .map_err(internal_error)?
                        .trim()
                        .to_string(),
                );
            }
            "company_name" => {
                company_name = Some(
                    field
                        .text()
                        .await
                        .map_err(internal_error)?
                        .trim()
                        .to_string(),
                );
            }
            "payroll" | "payroll.csv" => {
                let resolved_company_id = company_id
                    .clone()
                    .unwrap_or_else(|| format!("company_{}", Uuid::new_v4()));
                company_id = Some(resolved_company_id.clone());
                payroll_path = Some(
                    state
                        .file_storage
                        .store(
                            &resolved_company_id,
                            "payroll.csv",
                            field.bytes().await.map_err(internal_error)?.to_vec(),
                        )
                        .await
                        .map_err(internal_error)?
                        .to_string_lossy()
                        .into_owned(),
                );
            }
            "expenses" | "expenses.csv" => {
                let resolved_company_id = company_id
                    .clone()
                    .unwrap_or_else(|| format!("company_{}", Uuid::new_v4()));
                company_id = Some(resolved_company_id.clone());
                expenses_path = Some(
                    state
                        .file_storage
                        .store(
                            &resolved_company_id,
                            "expenses.csv",
                            field.bytes().await.map_err(internal_error)?.to_vec(),
                        )
                        .await
                        .map_err(internal_error)?
                        .to_string_lossy()
                        .into_owned(),
                );
            }
            _ => {
                let _ = field.bytes().await;
            }
        }
    }

    let company_id = company_id.ok_or_else(|| bad_request("company_id is required"))?;
    let company_name = company_name.unwrap_or_else(|| company_id.clone());

    if payroll_path.is_none() && expenses_path.is_none() {
        return Err(bad_request("at least one CSV file must be uploaded"));
    }

    upsert_company(&state.db_pool, &company_id, &company_name)
        .await
        .map_err(internal_error)?;

    let job = AnalysisJobPayload {
        job_id: Uuid::new_v4(),
        company_id: company_id.clone(),
        company_name,
        payroll_path,
        expenses_path,
        normalized_payload_path: None,
        status: JobStatus::Pending,
        attempts: 0,
    };

    insert_analysis_job(&state.db_pool, &job)
        .await
        .map_err(internal_error)?;
    state
        .job_queue
        .enqueue(&job)
        .await
        .map_err(internal_error)?;
    info!(job_id = %job.job_id, company_id = %job.company_id, "created upload job");

    Ok((
        StatusCode::ACCEPTED,
        Json(JobCreatedResponse {
            job_id: job.job_id,
            company_id,
            status: JobStatus::Pending.as_str(),
        }),
    ))
}

pub async fn get_job<Q, S>(
    State(state): State<AppState<Q, S>>,
    Path(job_id): Path<Uuid>,
) -> Result<Json<crate::db::models::JobWithResults>, (StatusCode, Json<ErrorResponse>)>
where
    Q: JobQueue,
    S: FileStorage,
{
    let maybe_job = fetch_job_with_results(&state.db_pool, job_id)
        .await
        .map_err(internal_error)?;

    maybe_job.map(Json).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "job not found".to_string(),
            }),
        )
    })
}

fn internal_error(error: impl std::fmt::Display) -> (StatusCode, Json<ErrorResponse>) {
    error!(error = %error, "request failed");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ErrorResponse {
            error: error.to_string(),
        }),
    )
}

fn bad_request(message: impl Into<String>) -> (StatusCode, Json<ErrorResponse>) {
    (
        StatusCode::BAD_REQUEST,
        Json(ErrorResponse {
            error: message.into(),
        }),
    )
}
