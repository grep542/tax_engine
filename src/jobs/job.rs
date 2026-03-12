use crate::db::models::JobStatus;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisJobPayload {
    pub job_id: Uuid,
    pub company_id: String,
    pub company_name: String,
    pub payroll_path: Option<String>,
    pub expenses_path: Option<String>,
    pub normalized_payload_path: Option<String>,
    pub status: JobStatus,
    pub attempts: i32,
}
