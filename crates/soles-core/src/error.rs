use thiserror::Error;

#[derive(Debug, Error)]
pub enum SolesError {
    #[error("error de SQLite: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("error de JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("error de CSV: {0}")]
    Csv(#[from] csv::Error),
    #[error("error de archivo: {0}")]
    Io(#[from] std::io::Error),
    #[error("datos inválidos: {0}")]
    Validation(String),
    #[error("no encontrado: {0}")]
    NotFound(String),
}

pub type Result<T> = std::result::Result<T, SolesError>;

impl SolesError {
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }
}

