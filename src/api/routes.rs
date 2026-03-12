use crate::api::handlers::{analyze_json, get_job, health, upload_csvs, AppState};
use crate::jobs::queue::JobQueue;
use crate::storage::FileStorage;
use axum::{
    routing::{get, post},
    Router,
};

pub fn build_router<Q, S>(state: AppState<Q, S>) -> Router
where
    Q: JobQueue + 'static,
    S: FileStorage + 'static,
{
    Router::new()
        .route("/health", get(health))
        .route("/analyze", post(analyze_json::<Q, S>))
        .route("/upload", post(upload_csvs::<Q, S>))
        .route("/job/{id}", get(get_job::<Q, S>))
        .with_state(state)
}
