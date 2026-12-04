//! Read-only JFrog Artifactory core.
//!
//! Holds every piece of JFrog logic: configuration, repository allowlist and
//! path checks, the REST client, version ordering and the services the MCP
//! server (and later the CLI) call. It knows nothing about MCP or CLI types.

mod client;
pub mod config;
pub mod error;
pub mod guard;
pub mod model;
mod service;
pub mod version;

pub use config::{Config, Secret};
pub use error::CoreError;
pub use model::*;

use client::JfClient;
use guard::Guard;

/// Entry point for all operations. Cheap to share behind an `Arc`.
#[derive(Debug)]
pub struct Core {
    cfg: Config,
    guard: Guard,
    client: JfClient,
}

impl Core {
    pub fn new(cfg: Config) -> Result<Self, CoreError> {
        let client = JfClient::new(&cfg)?;
        let guard = Guard::new(cfg.allowed_repos.clone());
        Ok(Self { cfg, guard, client })
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    /// Effective result limit: the caller's value, capped by `JFROG_MAX_RESULTS * 20`.
    fn limit(&self, requested: Option<usize>) -> usize {
        let max = self.cfg.max_results;
        requested
            .unwrap_or(max)
            .clamp(1, max.saturating_mul(20).max(1))
    }
}
