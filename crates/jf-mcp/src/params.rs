//! Tool input types. Field docs become the JSON Schema descriptions the model sees.

use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListRepositoriesParams {
    /// Optional package type filter, e.g. "Generic", "Docker", "Npm" (case-insensitive).
    #[serde(default)]
    pub package_type: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListFolderParams {
    /// Repository key, e.g. "my-generic-local". Must be in the allowlist.
    pub repo: String,
    /// Folder path inside the repository, e.g. "com/example/myapp". Empty for the repository root.
    #[serde(default)]
    pub path: String,
    /// List every file below the folder recursively (with size and sha256).
    #[serde(default)]
    pub deep: bool,
    /// Return files only, no folders.
    #[serde(default)]
    pub files_only: bool,
    /// Maximum entries to return (newest versions first). Defaults to the server limit.
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SearchParams {
    /// File name pattern; `*` and `?` are wildcards, e.g. "myapp-*-x64.zip". No '/'.
    pub pattern: String,
    /// Repositories to search. Defaults to every allowed repository.
    #[serde(default)]
    pub repos: Option<Vec<String>>,
    /// Maximum hits to return (newest versions first). Defaults to the server limit.
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct LatestVersionParams {
    /// Repository key, e.g. "my-generic-local".
    pub repo: String,
    /// Folder that holds one sub-folder per version, e.g. "com/example/myapp".
    pub base_path: String,
    /// Consider release candidates and other pre-releases (default false).
    #[serde(default)]
    pub include_prerelease: bool,
    /// Optional file name pattern to pick files of that version, e.g. "myapp-*-x64.zip".
    #[serde(default)]
    pub file_pattern: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DownloadLinkParams {
    /// Repository key, e.g. "my-generic-local".
    pub repo: String,
    /// Full file path inside the repository, e.g. "com/example/myapp/0.9.3/myapp-0.9.3-x64.zip". Preferred.
    #[serde(default)]
    pub path: Option<String>,
    /// File name or pattern to search for when `path` is unknown. Must match exactly one file.
    #[serde(default)]
    pub name: Option<String>,
}
