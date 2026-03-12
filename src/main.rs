use anyhow::Result;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tax_engine::ai::claude_client::ClaudeClient;
use tax_engine::api::handlers::AppState;
use tax_engine::config::{AppConfig, ServiceMode};
use tax_engine::db::queries::run_migrations;
use tax_engine::jobs::queue::RedisJobQueue;
use tax_engine::jobs::worker::WorkerService;
use tax_engine::server::run_server;
use tax_engine::storage::LocalFileStorage;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_thread_ids(true)
        .with_level(true)
        .compact()
        .init();

    let config = AppConfig::from_env()?;
    let db_pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;
    run_migrations(&db_pool).await?;

    let queue = Arc::new(RedisJobQueue::new(&config.redis_url).await?);
    let storage = Arc::new(LocalFileStorage::new(&config.upload_dir));
    tokio::fs::create_dir_all(storage.root()).await?;

    let ai_client = Arc::new(ClaudeClient::new(
        config.anthropic_api_key.clone(),
        config.anthropic_model.clone(),
    ));

    let state = AppState {
        db_pool: db_pool.clone(),
        job_queue: queue.clone(),
        file_storage: storage,
    };

    let worker = WorkerService {
        queue,
        db_pool: db_pool.clone(),
        ai_client,
        concurrency: config.worker_concurrency,
    };

    match config.service_mode {
        ServiceMode::Api => run_server(&config.bind_address, state).await?,
        ServiceMode::Worker => worker.run().await?,
        ServiceMode::All => {
            info!("starting API server and worker");
            tokio::try_join!(run_server(&config.bind_address, state), worker.run())?;
        }
    }

    Ok(())
}
