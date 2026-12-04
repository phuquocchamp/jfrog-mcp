use percent_encoding::percent_decode_str;
use serde::Deserialize;

use crate::{Core, CoreError, SearchHit, SearchResult, version::cmp_paths};

#[derive(Debug, Deserialize)]
struct RawSearch {
    #[serde(default)]
    results: Vec<RawHit>,
}

#[derive(Debug, Deserialize)]
struct RawHit {
    uri: String,
}

/// Turn `https://host/artifactory/api/storage/{repo}/{path}` into decoded `(repo, path)`.
fn split_storage_uri(uri: &str) -> Option<(String, String)> {
    let rest = &uri[uri.find("/api/storage/")? + "/api/storage/".len()..];
    let decoded = percent_decode_str(rest).decode_utf8().ok()?;
    let (repo, path) = decoded.split_once('/')?;
    Some((repo.to_owned(), path.to_owned()))
}

impl Core {
    /// Find files by name (`*` and `?` wildcards) in the given or all allowed repositories.
    pub async fn search(
        &self,
        pattern: &str,
        repos: Option<&[String]>,
        limit: Option<usize>,
    ) -> Result<SearchResult, CoreError> {
        let pattern = pattern.trim();
        if pattern.is_empty() || pattern.contains('/') {
            return Err(CoreError::BadInput(
                "pattern must be a file name (wildcards * and ? allowed), without '/'".into(),
            ));
        }
        if pattern.chars().all(|c| c == '*' || c == '?') {
            return Err(CoreError::BadInput(
                "pattern must contain at least one literal character".into(),
            ));
        }
        let repos = self.guard.select_repos(repos)?;

        let mut url = self.client.url(
            &["artifactory", "api", "search", "artifact"],
            &[] as &[&str],
        );
        url.query_pairs_mut()
            .append_pair("name", pattern)
            .append_pair("repos", &repos.join(","));
        let raw: RawSearch = match self
            .client
            .get_json(url, &format!("files matching '{pattern}'"))
            .await
        {
            Ok(r) => r,
            // Some Artifactory versions answer 404 for "no results".
            Err(CoreError::NotFound(_)) => RawSearch {
                results: Vec::new(),
            },
            Err(e) => return Err(e),
        };

        let mut hits: Vec<SearchHit> = raw
            .results
            .iter()
            .filter_map(|h| split_storage_uri(&h.uri))
            .filter(|(repo, _)| repos.contains(repo))
            .map(|(repo, path)| {
                let segs: Vec<String> = path.split('/').map(str::to_owned).collect();
                SearchHit {
                    url: self.client.download_url(&repo, &segs).to_string(),
                    name: segs.last().cloned().unwrap_or_default(),
                    repo,
                    path,
                }
            })
            .collect();
        hits.sort_by(|a, b| cmp_paths(&b.path, &a.path).then_with(|| a.repo.cmp(&b.repo)));
        let total = hits.len();
        hits.truncate(self.limit(limit));
        Ok(SearchResult {
            pattern: pattern.to_owned(),
            repos,
            truncated: total > hits.len(),
            total,
            hits,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::split_storage_uri;

    #[test]
    fn parses_storage_uri() {
        let (r, p) =
            split_storage_uri("https://h:443/artifactory/api/storage/my-repo/com/x/1.0/a%20b.zip")
                .unwrap();
        assert_eq!((r.as_str(), p.as_str()), ("my-repo", "com/x/1.0/a b.zip"));
        assert!(split_storage_uri("https://h/other").is_none());
    }
}
