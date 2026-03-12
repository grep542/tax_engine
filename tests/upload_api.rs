use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tax_engine::api::handlers::AppState;
use tax_engine::api::routes::build_router;
use tax_engine::jobs::job::AnalysisJobPayload;
use tax_engine::jobs::queue::JobQueue;
use tax_engine::storage::LocalFileStorage;
use tempfile::TempDir;
use tower::util::ServiceExt;

#[derive(Clone, Default)]
struct TestQueue;

#[async_trait]
impl JobQueue for TestQueue {
    async fn enqueue(&self, _job: &AnalysisJobPayload) -> anyhow::Result<()> {
        Ok(())
    }

    async fn dequeue(
        &self,
        _timeout: tokio::time::Duration,
    ) -> anyhow::Result<Option<AnalysisJobPayload>> {
        Ok(None)
    }
}

#[tokio::test]
#[ignore = "requires a running postgres database"]
async fn upload_endpoint_accepts_csvs() {
    let pool = PgPoolOptions::new()
        .connect("postgres://tax_user:tax_password@localhost:5432/tax_engine")
        .await
        .expect("postgres");

    let temp_dir = TempDir::new().expect("temp dir");
    let app = build_router(AppState {
        db_pool: pool,
        job_queue: Arc::new(TestQueue),
        file_storage: Arc::new(LocalFileStorage::new(temp_dir.path())),
    });

    let boundary = "X-BOUNDARY";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"company_id\"\r\n\r\ncompany_123\r\n\
         --{boundary}\r\nContent-Disposition: form-data; name=\"company_name\"\r\n\r\nABC Software\r\n\
         --{boundary}\r\nContent-Disposition: form-data; name=\"payroll\"; filename=\"payroll.csv\"\r\nContent-Type: text/csv\r\n\r\nEmployee ID,Employee Full Name,Annual Salary\n1,Alice,1000\r\n\
         --{boundary}--\r\n"
    );

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/upload")
                .header(
                    header::CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");

    assert_eq!(response.status(), StatusCode::ACCEPTED);
}
