use std::collections::BTreeMap;

use semver::Version;
use serde::Deserialize;

use super::{StorageItem, join, single_quote};
use crate::{
    Core, CoreError, DownloadLink, FileInfo, LatestVersion, ReleaseFile, VersionSource,
    guard::{glob_match, split_path},
    version,
};

/// Release manifests looked up in `base_path`, stable first.
const MANIFEST_STABLE: &str = "latest.json";
const MANIFEST_PRERELEASE: &str = "latest-rc.json";
/// How many version folders the folder fallback inspects before giving up.
const MAX_FOLDERS_SCANNED: usize = 10;

#[derive(Debug, Deserialize)]
struct Manifest {
    version: String,
    #[serde(default)]
    files: BTreeMap<String, ManifestFile>,
}

#[derive(Debug, Deserialize)]
struct ManifestFile {
    name: String,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    sha256: Option<String>,
}

fn matches(pattern: Option<&str>, name: &str) -> bool {
    pattern.is_none_or(|p| glob_match(p, name))
}

impl Core {
    /// Metadata of one file.
    pub async fn file_info(&self, repo: &str, path: &str) -> Result<FileInfo, CoreError> {
        self.guard.check_repo(repo)?;
        let segs = split_path(path)?;
        if segs.is_empty() {
            return Err(CoreError::BadInput("path must point to a file".into()));
        }
        let rel = join(&segs);
        let url = self
            .client
            .url(&["artifactory", "api", "storage", repo], &segs);
        let item: StorageItem = self
            .client
            .get_json(url, &format!("file {repo}/{rel}"))
            .await?;
        if item.children.is_some() {
            return Err(CoreError::BadInput(format!(
                "{repo}/{rel} is a folder; use list_folder"
            )));
        }
        let (sha256, sha1, md5) = match item.checksums {
            Some(c) => (c.sha256, c.sha1, c.md5),
            None => (None, None, None),
        };
        Ok(FileInfo {
            repo: repo.to_owned(),
            name: segs.last().cloned().unwrap_or_default(),
            url: self.client.download_url(repo, &segs).to_string(),
            path: rel,
            size: item.size.and_then(|s| s.parse().ok()),
            sha256,
            sha1,
            md5,
            mime_type: item.mime_type,
            created: item.created,
            created_by: item.created_by,
            last_modified: item.last_modified,
        })
    }

    /// Resolve a verified download link from `path`, or from a unique `name` match.
    pub async fn download_link(
        &self,
        repo: &str,
        path: Option<&str>,
        name: Option<&str>,
    ) -> Result<DownloadLink, CoreError> {
        self.guard.check_repo(repo)?;
        let path = match (
            path.map(str::trim).filter(|p| !p.is_empty()),
            name.map(str::trim).filter(|n| !n.is_empty()),
        ) {
            (Some(p), _) => p.to_owned(),
            (None, Some(n)) => {
                let found = self.search(n, Some(&[repo.to_owned()]), Some(10)).await?;
                match found.hits.as_slice() {
                    [] => {
                        return Err(CoreError::NotFound(format!(
                            "no file named '{n}' in {repo}"
                        )));
                    }
                    [one] => one.path.clone(),
                    many => {
                        return Err(CoreError::Ambiguous {
                            name: n.to_owned(),
                            total: found.total,
                            candidates: many.iter().map(|h| h.path.clone()).collect(),
                        });
                    }
                }
            }
            (None, None) => return Err(CoreError::BadInput("give `path` or `name`".into())),
        };
        let f = self.file_info(repo, &path).await?;
        Ok(DownloadLink {
            curl: format!(
                "curl -fL -H \"Authorization: Bearer $JFROG_ACCESS_TOKEN\" -o {} {}",
                single_quote(&f.name),
                single_quote(&f.url)
            ),
            repo: f.repo,
            path: f.path,
            name: f.name,
            url: f.url,
            size: f.size,
            sha256: f.sha256,
            last_modified: f.last_modified,
        })
    }

    /// Newest release under `base_path`: release manifest first, newest semver folder otherwise.
    pub async fn latest_version(
        &self,
        repo: &str,
        base_path: &str,
        include_prerelease: bool,
        file_pattern: Option<&str>,
    ) -> Result<LatestVersion, CoreError> {
        self.guard.check_repo(repo)?;
        let base = split_path(base_path)?;
        let pattern = file_pattern.map(str::trim).filter(|p| !p.is_empty());

        if let Some((manifest, ver)) = self.best_manifest(repo, &base, include_prerelease).await? {
            return self
                .resolve_manifest(repo, &base, manifest, ver, pattern)
                .await;
        }
        self.scan_folders(repo, &base, include_prerelease, pattern)
            .await
    }

    async fn best_manifest(
        &self,
        repo: &str,
        base: &[String],
        prerelease: bool,
    ) -> Result<Option<(Manifest, Version)>, CoreError> {
        let names: &[&str] = if prerelease {
            &[MANIFEST_STABLE, MANIFEST_PRERELEASE]
        } else {
            &[MANIFEST_STABLE]
        };
        let mut best: Option<(Manifest, Version)> = None;
        for name in names {
            let mut segs = base.to_vec();
            segs.push((*name).to_owned());
            let url = self.client.download_url(repo, &segs);
            let manifest: Manifest = match self
                .client
                .get_json(url, &format!("manifest {name}"))
                .await
            {
                Ok(m) => m,
                Err(CoreError::NotFound(_)) => continue,
                Err(CoreError::Decode(e)) => {
                    tracing::warn!(manifest = name, error = %e, "ignoring unreadable release manifest");
                    continue;
                }
                Err(e) => return Err(e),
            };
            let Some(ver) = version::parse(&manifest.version) else {
                tracing::warn!(manifest = name, version = %manifest.version, "manifest version is not semver; ignored");
                continue;
            };
            if !prerelease && version::is_prerelease(&ver) {
                continue;
            }
            if best.as_ref().is_none_or(|(_, b)| ver > *b) {
                best = Some((manifest, ver));
            }
        }
        Ok(best)
    }

    async fn resolve_manifest(
        &self,
        repo: &str,
        base: &[String],
        manifest: Manifest,
        ver: Version,
        pattern: Option<&str>,
    ) -> Result<LatestVersion, CoreError> {
        let mut dir = base.to_vec();
        dir.push(manifest.version.clone());
        let file = |platform: Option<String>, name: String, size, sha256| {
            let mut segs = dir.clone();
            segs.push(name.clone());
            ReleaseFile {
                platform,
                url: self.client.download_url(repo, &segs).to_string(),
                path: join(&segs),
                name,
                size,
                sha256,
            }
        };
        let mut files: Vec<ReleaseFile> = manifest
            .files
            .into_iter()
            .filter(|(_, f)| matches(pattern, &f.name))
            .map(|(platform, f)| file(Some(platform), f.name, f.size, f.sha256))
            .collect();
        let mut source = VersionSource::Manifest;
        let mut note = None;

        if files.is_empty() && pattern.is_some() {
            // The manifest lists one file per platform; look in the version folder for others.
            let listing = self
                .list_folder(repo, &join(&dir), false, true, Some(1000))
                .await?;
            for e in listing
                .entries
                .into_iter()
                .filter(|e| matches(pattern, &e.name))
                .take(10)
            {
                let info = self.file_info(repo, &e.path).await?;
                files.push(file(None, e.name, info.size, info.sha256));
            }
            source = VersionSource::ManifestFolder;
            if files.is_empty() {
                note = Some(format!(
                    "release {} has no file matching '{}'; call list_folder on {} to see its files",
                    manifest.version,
                    pattern.unwrap_or_default(),
                    join(&dir)
                ));
            }
        }
        Ok(LatestVersion {
            repo: repo.to_owned(),
            base_path: join(base),
            prerelease: version::is_prerelease(&ver),
            version: manifest.version,
            source,
            files,
            note,
        })
    }

    async fn scan_folders(
        &self,
        repo: &str,
        base: &[String],
        prerelease: bool,
        pattern: Option<&str>,
    ) -> Result<LatestVersion, CoreError> {
        let listing = self
            .list_folder(repo, &join(base), false, false, Some(usize::MAX))
            .await?;
        let mut versions: Vec<(Version, String)> = listing
            .entries
            .into_iter()
            .filter(|e| e.folder)
            .filter_map(|e| version::parse(&e.name).map(|v| (v, e.name)))
            .filter(|(v, _)| prerelease || !version::is_prerelease(v))
            .collect();
        if versions.is_empty() {
            return Err(CoreError::NotFound(format!(
                "no version folders under {repo}/{}",
                join(base)
            )));
        }
        versions.sort_by(|a, b| b.0.cmp(&a.0));

        for (ver, name) in versions.iter().take(MAX_FOLDERS_SCANNED) {
            let mut dir = base.to_vec();
            dir.push(name.clone());
            let files = self
                .list_folder(repo, &join(&dir), false, true, Some(1000))
                .await?;
            let matched: Vec<_> = files
                .entries
                .into_iter()
                .filter(|e| matches(pattern, &e.name))
                .take(10)
                .collect();
            if matched.is_empty() {
                continue;
            }
            let mut out = Vec::with_capacity(matched.len());
            for e in matched {
                let info = self.file_info(repo, &e.path).await?;
                out.push(ReleaseFile {
                    platform: None,
                    name: info.name,
                    path: info.path,
                    url: info.url,
                    size: info.size,
                    sha256: info.sha256,
                });
            }
            let skipped = versions.iter().take_while(|(v, _)| v > ver).count();
            return Ok(LatestVersion {
                repo: repo.to_owned(),
                base_path: join(base),
                version: name.clone(),
                prerelease: version::is_prerelease(ver),
                source: VersionSource::Folders,
                files: out,
                note: (skipped > 0).then(|| {
                    format!("{skipped} newer version folder(s) have no file matching the pattern")
                }),
            });
        }
        Err(CoreError::NotFound(format!(
            "none of the {} newest versions under {repo}/{} has a file matching '{}'",
            versions.len().min(MAX_FOLDERS_SCANNED),
            join(base),
            pattern.unwrap_or("*")
        )))
    }
}
