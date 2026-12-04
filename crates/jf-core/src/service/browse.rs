use serde::Deserialize;

use super::{StorageItem, join};
use crate::{
    Core, CoreError, FolderEntry, FolderListing, RepoList, RepoSummary, ServerStatus,
    guard::split_path, version::cmp_names,
};

#[derive(Debug, Deserialize)]
struct VersionInfo {
    version: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawRepo {
    key: String,
    #[serde(default, rename = "type")]
    repo_type: Option<String>,
    #[serde(default)]
    package_type: Option<String>,
    #[serde(default)]
    description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DeepList {
    #[serde(default)]
    files: Vec<DeepFile>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeepFile {
    uri: String,
    #[serde(default)]
    size: Option<i64>,
    #[serde(default)]
    last_modified: Option<String>,
    #[serde(default)]
    folder: bool,
    #[serde(default)]
    sha2: Option<String>,
}

impl Core {
    /// Check the token and report the server version.
    pub async fn status(&self) -> Result<ServerStatus, CoreError> {
        let url = self
            .client
            .url(&["artifactory", "api", "system", "version"], &[] as &[&str]);
        let v: VersionInfo = self.client.get_json(url, "system version").await?;
        Ok(ServerStatus {
            base_url: self.cfg.base_url.to_string(),
            artifactory_version: v.version,
            allowed_repos: self.guard.allowed().to_vec(),
        })
    }

    /// Repositories the token can see, restricted to the allowlist.
    pub async fn list_repositories(
        &self,
        package_type: Option<&str>,
    ) -> Result<RepoList, CoreError> {
        let url = self
            .client
            .url(&["artifactory", "api", "repositories"], &[] as &[&str]);
        let raw: Vec<RawRepo> = self.client.get_json(url, "repository list").await?;
        let repositories = raw
            .into_iter()
            .filter(|r| self.guard.allowed().contains(&r.key))
            .filter(|r| match (package_type, &r.package_type) {
                (None, _) => true,
                (Some(want), Some(have)) => want.eq_ignore_ascii_case(have),
                (Some(_), None) => false,
            })
            .map(|r| RepoSummary {
                key: r.key,
                repo_type: r.repo_type,
                package_type: r.package_type,
                description: r.description,
            })
            .collect();
        Ok(RepoList { repositories })
    }

    /// List a folder. With `deep`, list every file below it (recursive).
    pub async fn list_folder(
        &self,
        repo: &str,
        path: &str,
        deep: bool,
        files_only: bool,
        limit: Option<usize>,
    ) -> Result<FolderListing, CoreError> {
        self.guard.check_repo(repo)?;
        let segs = split_path(path)?;
        let rel = join(&segs);
        let what = format!("folder {repo}/{rel}");
        let mut url = self
            .client
            .url(&["artifactory", "api", "storage", repo], &segs);
        let prefix = |child: &str| {
            let child = child.trim_start_matches('/');
            if rel.is_empty() {
                child.to_owned()
            } else {
                format!("{rel}/{child}")
            }
        };

        let mut entries: Vec<FolderEntry> = if deep {
            url.query_pairs_mut()
                .append_key_only("list")
                .append_pair("deep", "1")
                .append_pair("listFolders", if files_only { "0" } else { "1" });
            let raw: DeepList = self.client.get_json(url, &what).await?;
            raw.files
                .into_iter()
                .map(|f| FolderEntry {
                    name: f.uri.rsplit('/').next().unwrap_or_default().to_owned(),
                    path: prefix(&f.uri),
                    folder: f.folder,
                    size: f.size.and_then(|s| u64::try_from(s).ok()),
                    last_modified: f.last_modified,
                    sha256: f.sha2,
                })
                .collect()
        } else {
            let item: StorageItem = self.client.get_json(url, &what).await?;
            let children = item.children.ok_or_else(|| {
                CoreError::BadInput(format!("{repo}/{rel} is a file, not a folder"))
            })?;
            children
                .into_iter()
                .filter(|c| !(files_only && c.folder))
                .map(|c| FolderEntry {
                    name: c.uri.trim_start_matches('/').to_owned(),
                    path: prefix(&c.uri),
                    folder: c.folder,
                    size: None,
                    last_modified: None,
                    sha256: None,
                })
                .collect()
        };

        // Newest first, so truncation drops the oldest entries.
        entries.sort_by(|a, b| {
            crate::version::cmp_paths(&b.path, &a.path).then_with(|| cmp_names(&b.name, &a.name))
        });
        let total = entries.len();
        let limit = self.limit(limit);
        entries.truncate(limit);
        Ok(FolderListing {
            repo: repo.to_owned(),
            path: rel,
            truncated: total > entries.len(),
            total,
            entries,
        })
    }
}
