//! Configuration from OS environment variables, read once at start-up.

use std::{fmt, time::Duration};

use reqwest::Url;

use crate::CoreError;

pub const ENV_URL: &str = "JFROG_URL";
pub const ENV_TOKEN: &str = "JFROG_ACCESS_TOKEN";
pub const ENV_ALLOWED_REPOS: &str = "JFROG_ALLOWED_REPOS";
pub const ENV_TIMEOUT: &str = "JFROG_TIMEOUT_SECS";
pub const ENV_MAX_RESULTS: &str = "JFROG_MAX_RESULTS";

const DEFAULT_TIMEOUT_SECS: u64 = 15;
const DEFAULT_MAX_RESULTS: usize = 50;

/// A value that must never appear in logs or debug output.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    /// Base URL without `/artifactory`, e.g. `https://artifacts.example.com/`.
    pub base_url: Url,
    pub token: Secret,
    pub allowed_repos: Vec<String>,
    pub timeout: Duration,
    pub max_results: usize,
}

impl Config {
    /// Read the configuration from the process environment.
    pub fn from_env() -> Result<Self, CoreError> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    /// Read the configuration through `lookup` (used by tests).
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, CoreError> {
        let get = |k: &str| {
            lookup(k)
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        let missing = |k: &str| CoreError::Config(format!("{k} is not set or empty"));

        let base_url = parse_base_url(&get(ENV_URL).ok_or_else(|| missing(ENV_URL))?)?;
        let token = Secret::new(get(ENV_TOKEN).ok_or_else(|| missing(ENV_TOKEN))?);

        let allowed_repos: Vec<String> = get(ENV_ALLOWED_REPOS)
            .ok_or_else(|| missing(ENV_ALLOWED_REPOS))?
            .split(',')
            .map(|r| r.trim().to_owned())
            .filter(|r| !r.is_empty())
            .collect();
        if allowed_repos.is_empty() {
            return Err(missing(ENV_ALLOWED_REPOS));
        }
        if let Some(bad) = allowed_repos
            .iter()
            .find(|r| r.contains('/') || r.contains(char::is_whitespace))
        {
            return Err(CoreError::Config(format!(
                "{ENV_ALLOWED_REPOS}: invalid repository key '{bad}'"
            )));
        }

        let timeout = Duration::from_secs(parse_num(
            get(ENV_TIMEOUT),
            ENV_TIMEOUT,
            DEFAULT_TIMEOUT_SECS,
        )?);
        let max_results = parse_num(get(ENV_MAX_RESULTS), ENV_MAX_RESULTS, DEFAULT_MAX_RESULTS)?;

        Ok(Self {
            base_url,
            token,
            allowed_repos,
            timeout,
            max_results,
        })
    }
}

fn parse_num<T: std::str::FromStr + PartialOrd + From<u8>>(
    raw: Option<String>,
    key: &str,
    default: T,
) -> Result<T, CoreError> {
    match raw {
        None => Ok(default),
        Some(v) => match v.parse::<T>() {
            Ok(n) if n > T::from(0) => Ok(n),
            _ => Err(CoreError::Config(format!(
                "{key} must be a positive integer, got '{v}'"
            ))),
        },
    }
}

/// Accepts `https://host`, `https://host/`, `https://host/artifactory`.
/// Plain `http` is only allowed for localhost (tests, local proxies).
fn parse_base_url(raw: &str) -> Result<Url, CoreError> {
    let mut url = Url::parse(raw)
        .map_err(|e| CoreError::Config(format!("{ENV_URL} is not a valid URL: {e}")))?;
    let local = matches!(
        url.host_str(),
        Some("localhost" | "127.0.0.1" | "::1" | "[::1]")
    );
    match url.scheme() {
        "https" => {}
        "http" if local => {}
        s => {
            return Err(CoreError::Config(format!(
                "{ENV_URL} must use https (got {s})"
            )));
        }
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(CoreError::Config(format!(
            "{ENV_URL} must not contain a query or fragment"
        )));
    }
    let path = url.path().trim_end_matches('/');
    let path = path.strip_suffix("/artifactory").unwrap_or(path).to_owned();
    url.set_path(&format!("{path}/"));
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cfg(pairs: &[(&str, &str)]) -> Result<Config, CoreError> {
        let m: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Config::from_lookup(|k| m.get(k).cloned())
    }

    const OK: [(&str, &str); 3] = [
        (ENV_URL, "https://artifacts.example.com/artifactory/"),
        (ENV_TOKEN, "secret-token"),
        (ENV_ALLOWED_REPOS, " repo-a , repo-b,, "),
    ];

    #[test]
    fn parses_and_normalises() {
        let c = cfg(&OK).unwrap();
        assert_eq!(c.base_url.as_str(), "https://artifacts.example.com/");
        assert_eq!(c.allowed_repos, ["repo-a", "repo-b"]);
        assert_eq!(c.timeout, Duration::from_secs(15));
        assert_eq!(c.max_results, 50);
    }

    #[test]
    fn token_is_redacted_in_debug() {
        let c = cfg(&OK).unwrap();
        let dbg = format!("{c:?}");
        assert!(!dbg.contains("secret-token"), "{dbg}");
        assert!(dbg.contains("***"));
    }

    #[test]
    fn empty_allowlist_is_rejected() {
        let mut p = OK.to_vec();
        p[2] = (ENV_ALLOWED_REPOS, " , ");
        let e = cfg(&p).unwrap_err().to_string();
        assert!(e.contains(ENV_ALLOWED_REPOS), "{e}");
    }

    #[test]
    fn missing_token_is_rejected() {
        let e = cfg(&OK[..1]).unwrap_err().to_string();
        assert!(e.contains(ENV_TOKEN), "{e}");
    }

    #[test]
    fn http_only_for_localhost() {
        let mut p = OK.to_vec();
        p[0] = (ENV_URL, "http://artifacts.example.com");
        assert!(cfg(&p).is_err());
        p[0] = (ENV_URL, "http://127.0.0.1:8080");
        assert_eq!(cfg(&p).unwrap().base_url.as_str(), "http://127.0.0.1:8080/");
    }

    #[test]
    fn bad_numbers_are_rejected() {
        let mut p = OK.to_vec();
        p.push((ENV_TIMEOUT, "0"));
        assert!(cfg(&p).is_err());
        p.pop();
        p.push((ENV_MAX_RESULTS, "abc"));
        assert!(cfg(&p).is_err());
    }
}
