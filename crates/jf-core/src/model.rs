//! Output models. Field names are snake_case; absent values are omitted.

use serde::Serialize;

#[cfg(feature = "schema")]
use schemars::JsonSchema;

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct ServerStatus {
    pub base_url: String,
    pub artifactory_version: String,
    pub allowed_repos: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct RepoSummary {
    pub key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct RepoList {
    pub repositories: Vec<RepoSummary>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct FolderEntry {
    pub name: String,
    /// Path inside the repository.
    pub path: String,
    pub folder: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct FolderListing {
    pub repo: String,
    pub path: String,
    /// Newest version first (semver-aware), then other names.
    pub entries: Vec<FolderEntry>,
    pub total: usize,
    /// True when `entries` was cut to the result limit.
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct SearchHit {
    pub repo: String,
    pub path: String,
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct SearchResult {
    pub pattern: String,
    pub repos: Vec<String>,
    /// Newest version first (semver-aware path order).
    pub hits: Vec<SearchHit>,
    pub total: usize,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct FileInfo {
    pub repo: String,
    pub path: String,
    pub name: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha1: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct DownloadLink {
    pub repo: String,
    pub path: String,
    pub name: String,
    /// Direct URL. Requires authentication (Bearer token); anonymous access returns 401.
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_modified: Option<String>,
    /// Ready-to-run download command that reads the token from $JFROG_ACCESS_TOKEN.
    pub curl: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum VersionSource {
    /// Taken from the release manifest (`latest.json` / `latest-rc.json`) published next to the versions.
    Manifest,
    /// Manifest version, but files listed from its folder because the manifest did not list a match.
    ManifestFolder,
    /// No manifest: newest semver folder that holds matching files.
    Folders,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct ReleaseFile {
    /// Platform key from the manifest, e.g. `win32-x64`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    pub name: String,
    pub path: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub struct LatestVersion {
    pub repo: String,
    pub base_path: String,
    pub version: String,
    pub prerelease: bool,
    pub source: VersionSource,
    pub files: Vec<ReleaseFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}
