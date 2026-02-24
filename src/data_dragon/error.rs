use thiserror::Error;

#[derive(Debug, Error)]
pub enum DataDragonError {
    #[error("Unimplemented: {0}")]
    Unimplemented(String),

    #[error("Version not found: {0}")]
    VersionNotFound(String),

    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),

    #[error(transparent)]
    Serde(#[from] serde_json::Error),

    #[error("Failed to assert type of JSON value: want {0}, got {0}")]
    TypeAssertion(String, String),

    #[error(transparent)]
    Arkiv(#[from] arkiv::Error),
}
