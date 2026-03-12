use thiserror::Error;

#[derive(Debug, Error)]
pub enum TaxEngineError {
    #[error("configuration error: {0}")]
    Config(String),
}
