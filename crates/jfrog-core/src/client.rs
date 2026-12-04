//! Thin authenticated HTTP client for the Artifactory REST API.

use reqwest::{Client, Response, StatusCode, Url};
use serde::de::DeserializeOwned;

use crate::{Config, CoreError, Secret};

#[derive(Debug)]
pub(crate) struct JfClient {
    http: Client,
    base: Url,
    token: Secret,
}

impl JfClient {
    pub fn new(cfg: &Config) -> Result<Self, CoreError> {
        let http = Client::builder()
            .timeout(cfg.timeout)
            .user_agent(concat!("jfrog-core/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| CoreError::Config(format!("cannot build HTTP client: {e}")))?;
        Ok(Self {
            http,
            base: cfg.base_url.clone(),
            token: cfg.token.clone(),
        })
    }

    /// `base` + fixed `prefix` segments + caller `segments`, each percent-encoded.
    pub fn url<S: AsRef<str>>(&self, prefix: &[&str], segments: &[S]) -> Url {
        let mut url = self.base.clone();
        {
            let mut p = url.path_segments_mut().expect("base URL is http(s)");
            p.pop_if_empty();
            p.extend(prefix);
            p.extend(segments.iter().map(AsRef::as_ref));
        }
        url
    }

    /// Public download URL for a file: `{base}/artifactory/{repo}/{path}`.
    pub fn download_url(&self, repo: &str, segments: &[String]) -> Url {
        self.url(&["artifactory", repo], segments)
    }

    async fn send(&self, url: Url, what: &str) -> Result<Response, CoreError> {
        tracing::debug!(%url, "GET");
        let resp = self
            .http
            .get(url)
            .bearer_auth(self.token.expose())
            .send()
            .await?;
        let status = resp.status();
        if status.is_success() {
            return Ok(resp);
        }
        Err(match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => CoreError::Unauthorized {
                status: status.as_u16(),
            },
            StatusCode::NOT_FOUND => CoreError::NotFound(what.to_owned()),
            _ => {
                let body = resp.text().await.unwrap_or_default();
                let message: String = body.chars().take(300).collect();
                CoreError::Http {
                    status: status.as_u16(),
                    message,
                }
            }
        })
    }

    pub async fn get_json<T: DeserializeOwned>(
        &self,
        url: Url,
        what: &str,
    ) -> Result<T, CoreError> {
        let resp = self.send(url, what).await?;
        let bytes = resp.bytes().await?;
        serde_json::from_slice(&bytes).map_err(|e| CoreError::Decode(format!("{what}: {e}")))
    }
}
