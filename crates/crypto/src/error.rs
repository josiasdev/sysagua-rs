#[derive(Debug, thiserror::Error)]
pub enum CryptoError {
    #[error("invalid config: {0}")]
    Config(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid response: {0}")]
    InvalidResponse(String),
}
