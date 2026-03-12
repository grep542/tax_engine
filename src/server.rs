use crate::api::handlers::AppState;
use crate::api::routes::build_router;
use crate::jobs::queue::JobQueue;
use crate::storage::FileStorage;
use anyhow::Result;
use axum::http::{HeaderValue, Method};
use tokio::net::TcpListener;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing::info;

pub async fn run_server<Q, S>(bind_address: &str, state: AppState<Q, S>) -> Result<()>
where
    Q: JobQueue + 'static,
    S: FileStorage + 'static,
{
    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:3001".parse::<HeaderValue>()?,
            "http://127.0.0.1:3001".parse::<HeaderValue>()?,
        ])
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers(tower_http::cors::Any);

    let app = build_router(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());
    let listener = TcpListener::bind(bind_address).await?;
    info!(bind_address, "HTTP API listening");
    axum::serve(listener, app).await?;
    Ok(())
}
