use thiserror::Error;

/// Errors returned by `cocos-core` operations.
#[derive(Debug, Error)]
pub enum CocosError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("json parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid routine or exercise: {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, CocosError>;
