use thiserror::Error;

/// Errors from the core. Messages are written for the person or model reading
/// them and never contain the token.
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("repository '{repo}' is not allowed (JFROG_ALLOWED_REPOS: {})", allowed.join(", "))]
    RepoNotAllowed { repo: String, allowed: Vec<String> },

    #[error("invalid input: {0}")]
    BadInput(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("'{name}' matches {total} files; call again with `path` set to one of: {}", candidates.join(", "))]
    Ambiguous {
        name: String,
        total: usize,
        candidates: Vec<String>,
    },

    #[error(
        "JFrog rejected the access token (HTTP {status}): it is missing, expired or lacks read permission"
    )]
    Unauthorized { status: u16 },

    #[error("JFrog returned HTTP {status}: {message}")]
    Http { status: u16, message: String },

    #[error("cannot reach JFrog: {0}")]
    Network(String),

    #[error("unexpected response from JFrog: {0}")]
    Decode(String),
}

impl CoreError {
    /// True when the caller can fix the problem by changing the input.
    pub fn is_user_error(&self) -> bool {
        matches!(
            self,
            Self::RepoNotAllowed { .. }
                | Self::BadInput(_)
                | Self::NotFound(_)
                | Self::Ambiguous { .. }
                | Self::Unauthorized { .. }
        )
    }
}

impl From<reqwest::Error> for CoreError {
    fn from(e: reqwest::Error) -> Self {
        if e.is_timeout() {
            Self::Network(format!("request timed out ({e})"))
        } else if e.is_decode() {
            Self::Decode(e.to_string())
        } else {
            Self::Network(e.to_string())
        }
    }
}
