use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("{0}")]
    Message(String),

    #[error("plugin not found: {0}")]
    PluginNotFound(String),

    #[error("plugin not supported on {os}/{arch}: {id}")]
    UnsupportedOs { id: String, os: String, arch: String },

    #[error("permission denied: {0}")]
    PermissionDenied(String),

    #[error("checksum mismatch for {path}: expected {expected}, got {actual}")]
    ChecksumMismatch {
        path: String,
        expected: String,
        actual: String,
    },

    #[error("install adapter '{0}' unavailable on this host")]
    AdapterUnavailable(String),

    #[error("command failed: {cmd}: {detail}")]
    CommandFailed { cmd: String, detail: String },

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),

    #[error(transparent)]
    Http(#[from] reqwest::Error),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl Error {
    pub fn msg(s: impl Into<String>) -> Self {
        Self::Message(s.into())
    }
}
