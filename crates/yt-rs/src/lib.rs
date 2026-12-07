// modules live in `foo.rs` next to a `foo/` dir, never `foo/mod.rs`
#![deny(clippy::mod_module_files)]

mod clients;
mod constants;
mod models;

pub use clients::*;
pub use models::*;

use reqwest::StatusCode;

#[derive(thiserror::Error, Debug)]
pub enum YouTrackError {
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),

    #[error(transparent)]
    Uri(#[from] url::ParseError),

    #[error(transparent)]
    Decode(#[from] serde_json::Error),

    #[error("Unexpected HTTP status {status}: {body}")]
    UnexpectedStatus { status: StatusCode, body: String },

    /// The request would reach something other than intended — an id of `.`,
    /// `..` or empty, or a download URL on another host. Nothing was sent.
    #[error("Refused request path {0}")]
    InvalidPath(String),

    #[error("YouTrack API error {status}: {error}")]
    Api { status: StatusCode, error: models::ApiError },
}
impl YouTrackError {
    /// HTTP status the server answered with, whichever variant carries it.
    /// `None` when no response arrived (connection, bad id, bad host) or it
    /// was a success that failed to decode.
    pub fn status(&self) -> Option<StatusCode> {
        match self {
            Self::Api { status, .. } | Self::UnexpectedStatus { status, .. } => Some(*status),
            Self::Reqwest(e) => e.status(),
            _ => None,
        }
    }
}

pub type Result<T> = std::result::Result<T, YouTrackError>;
