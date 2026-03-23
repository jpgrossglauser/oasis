use thiserror::Error;

#[derive(Debug, Error)]
pub enum MatrixError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Matrix API error {status}: {body}")]
    Api { status: u16, body: String },

    #[error("Not authenticated — call login() first")]
    NotAuthenticated,

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("URL parse error: {0}")]
    Url(#[from] url::ParseError),

    #[error("{0}")]
    Other(String),
}
