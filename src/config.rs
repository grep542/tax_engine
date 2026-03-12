use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub redis_url: String,
    pub anthropic_api_key: String,
    pub anthropic_model: String,
    pub upload_dir: String,
    pub bind_address: String,
    pub worker_concurrency: usize,
    pub service_mode: ServiceMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceMode {
    Api,
    Worker,
    All,
}

impl ServiceMode {
    fn from_env(value: String) -> Self {
        match value.to_lowercase().as_str() {
            "api" => Self::Api,
            "worker" => Self::Worker,
            _ => Self::All,
        }
    }
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        Ok(Self {
            database_url: std::env::var("DATABASE_URL")
                .context("DATABASE_URL must be set in the environment or .env")?,
            redis_url: std::env::var("REDIS_URL")
                .context("REDIS_URL must be set in the environment or .env")?,
            anthropic_api_key: std::env::var("ANTHROPIC_API_KEY")
                .context("ANTHROPIC_API_KEY must be set in the environment or .env")?,
            anthropic_model: std::env::var("ANTHROPIC_MODEL")
                .unwrap_or_else(|_| "claude-sonnet-4-20250514".to_string()),
            upload_dir: std::env::var("UPLOAD_DIR").unwrap_or_else(|_| "uploads".to_string()),
            bind_address: std::env::var("BIND_ADDRESS")
                .unwrap_or_else(|_| "0.0.0.0:3000".to_string()),
            worker_concurrency: std::env::var("WORKER_CONCURRENCY")
                .ok()
                .and_then(|value| value.parse::<usize>().ok())
                .filter(|value| *value > 0)
                .unwrap_or(4),
            service_mode: ServiceMode::from_env(
                std::env::var("SERVICE_MODE").unwrap_or_else(|_| "all".to_string()),
            ),
        })
    }
}
