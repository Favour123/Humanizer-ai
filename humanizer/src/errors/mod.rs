use std::path::PathBuf;
use thiserror::Error;

/// Typed errors returned by the Humanizer core library.
#[derive(Debug, Error)]
pub enum HumanizerError {
    #[error("I/O error at '{path}': {source}")]
    IoPath {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Failed to parse configuration file '{path}': {message}")]
    ConfigParse { path: PathBuf, message: String },

    #[error("Invalid configuration: {0}")]
    ConfigValidation(String),

    #[error("Refusing to overwrite existing file '{path}' without explicit --force flag")]
    RefuseOverwrite { path: PathBuf },

    #[error("Unknown writing context '{0}'")]
    UnknownContext(String),

    #[error("Semantic preservation check failed: {0}")]
    SemanticViolation(String),

    #[error("Protected span restoration mismatch: expected {expected} spans, restored {actual}")]
    ProtectionMismatch { expected: usize, actual: usize },

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Embedding provider error: {0}")]
    Embedding(String),
}

pub type Result<T> = std::result::Result<T, HumanizerError>;
