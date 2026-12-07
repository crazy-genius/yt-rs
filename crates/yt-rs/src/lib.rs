// modules live in `foo.rs` next to a `foo/` dir, never `foo/mod.rs`
#![deny(clippy::mod_module_files)]

mod clients;
mod constants;
mod models;

pub use clients::*;
pub use models::*;

use reqwest::StatusCode;

#[derive(thiserror::Error, Debug)]
pub enum YoutrackError {
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),

    #[error(transparent)]
    Uri(#[from] url::ParseError),

    #[error(transparent)]
    Decode(#[from] serde_json::Error),

    #[error("Unexpected HTTP status {status}: {body}")]
    UnexpectedStatus { status: StatusCode, body: String },

    /// An id was `.`, `..` or empty, which would send the request to another resource.
    #[error("Invalid id in request path {0}")]
    InvalidPath(String),

    #[error("Api error {0}")]
    ApiError(models::ApiError),
}

pub type Result<T> = std::result::Result<T, YoutrackError>;
