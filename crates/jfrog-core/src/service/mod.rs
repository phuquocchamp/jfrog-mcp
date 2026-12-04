//! Services: one file per tool group. Each is an `impl Core` block.

mod browse;
mod release;
mod search;

use serde::Deserialize;

/// Raw `GET /api/storage/{repo}/{path}` response (file or folder).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StorageItem {
    #[serde(default)]
    pub created: Option<String>,
    #[serde(default)]
    pub created_by: Option<String>,
    #[serde(default)]
    pub last_modified: Option<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
    /// Artifactory sends size as a string.
    #[serde(default)]
    pub size: Option<String>,
    #[serde(default)]
    pub checksums: Option<Checksums>,
    /// Present only for folders.
    #[serde(default)]
    pub children: Option<Vec<StorageChild>>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Checksums {
    pub sha1: Option<String>,
    pub md5: Option<String>,
    pub sha256: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct StorageChild {
    pub uri: String,
    pub folder: bool,
}

/// Join clean segments back into a repository path.
pub(crate) fn join(segments: &[String]) -> String {
    segments.join("/")
}

pub(crate) fn single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}
