//! Integration tests against a mock Artifactory (response shapes copied from 7.173.21).

use jfrog_core::{Config, Core, CoreError, VersionSource};
use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, method, path, query_param},
};

const REPO: &str = "my-generic-local";
const BASE: &str = "com/example/myapp";
const TOKEN: &str = "test-token";

async fn setup() -> (MockServer, Core) {
    let server = MockServer::start().await;
    let uri = server.uri();
    let cfg = Config::from_lookup(|k| match k {
        "JFROG_URL" => Some(uri.clone()),
        "JFROG_ACCESS_TOKEN" => Some(TOKEN.into()),
        "JFROG_ALLOWED_REPOS" => Some(format!("{REPO},other-repo")),
        _ => None,
    })
    .unwrap();
    (server, Core::new(cfg).unwrap())
}

fn storage(p: &str) -> String {
    format!("/artifactory/api/storage/{REPO}/{p}")
}

fn folder(children: &[(&str, bool)]) -> serde_json::Value {
    json!({
        "repo": REPO, "path": "/x", "created": "2026-01-01T00:00:00.000Z",
        "children": children.iter().map(|(n, f)| json!({"uri": format!("/{n}"), "folder": f})).collect::<Vec<_>>()
    })
}

fn file(name: &str, size: u64, sha: &str) -> serde_json::Value {
    json!({
        "repo": REPO, "path": format!("/x/{name}"), "created": "2026-11-25T04:20:32.614Z", "createdBy": "ci",
        "lastModified": "2026-11-25T04:20:32.614Z", "mimeType": "application/zip", "size": size.to_string(),
        "checksums": {"sha1": "s1", "md5": "m5", "sha256": sha},
        "downloadUri": format!("https://example:443/artifactory/{REPO}/x/{name}")
    })
}

async fn mount_get(server: &MockServer, p: &str, status: u16, body: serde_json::Value) {
    Mock::given(method("GET"))
        .and(path(p))
        .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(server)
        .await;
}

#[tokio::test]
async fn list_folder_sorts_versions_newest_first_and_truncates() {
    let (s, core) = setup().await;
    mount_get(
        &s,
        &storage(BASE),
        200,
        folder(&[
            ("0.9.3", true),
            ("0.10.0-rc.9", true),
            ("0.10.0-rc.23", true),
            ("latest.json", false),
        ]),
    )
    .await;

    let l = core
        .list_folder(REPO, BASE, false, false, Some(2))
        .await
        .unwrap();
    let names: Vec<_> = l.entries.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["0.10.0-rc.23", "0.10.0-rc.9"]);
    assert_eq!((l.total, l.truncated), (4, true));
    assert_eq!(l.entries[0].path, "com/example/myapp/0.10.0-rc.23");
}

#[tokio::test]
async fn latest_uses_stable_manifest() {
    let (s, core) = setup().await;
    mount_get(
        &s,
        &format!("/artifactory/{REPO}/{BASE}/latest.json"),
        200,
        json!({
            "version": "0.9.3",
            "files": {
                "win32-x64": {"name": "myapp-0.9.3-x64.zip", "size": 187739651u64, "sha256": "aa"},
                "linux-x64": {"name": "myapp-0.9.3-x64.tar.gz", "size": 1u64, "sha256": "bb"}
            }
        }),
    )
    .await;

    let v = core
        .latest_version(REPO, BASE, false, Some("*-x64.zip"))
        .await
        .unwrap();
    assert_eq!(v.version, "0.9.3");
    assert_eq!(v.source, VersionSource::Manifest);
    assert_eq!(v.files.len(), 1);
    let f = &v.files[0];
    assert_eq!(f.platform.as_deref(), Some("win32-x64"));
    assert_eq!(f.path, "com/example/myapp/0.9.3/myapp-0.9.3-x64.zip");
    assert_eq!(
        f.url,
        format!(
            "{}/artifactory/{REPO}/com/example/myapp/0.9.3/myapp-0.9.3-x64.zip",
            s.uri()
        )
    );
    assert_eq!(f.sha256.as_deref(), Some("aa"));
}

#[tokio::test]
async fn latest_prerelease_picks_higher_manifest() {
    let (s, core) = setup().await;
    mount_get(
        &s,
        &format!("/artifactory/{REPO}/{BASE}/latest.json"),
        200,
        json!({"version": "0.9.3", "files": {}}),
    )
    .await;
    mount_get(
        &s,
        &format!("/artifactory/{REPO}/{BASE}/latest-rc.json"),
        200,
        json!({"version": "0.10.0-rc.23", "files": {
        "win32-x64": {"name": "myapp-0.10.0-rc.23-x64.zip"}}}),
    )
    .await;

    let v = core.latest_version(REPO, BASE, true, None).await.unwrap();
    assert_eq!((v.version.as_str(), v.prerelease), ("0.10.0-rc.23", true));
}

#[tokio::test]
async fn latest_without_manifest_skips_folders_without_matching_file() {
    let (s, core) = setup().await;
    // No latest.json -> 404 (wiremock default). 0.9.4 only has a tar.gz, the rc is skipped as prerelease.
    mount_get(
        &s,
        &storage(BASE),
        200,
        folder(&[("0.9.3", true), ("0.9.4", true), ("0.10.0-rc.23", true)]),
    )
    .await;
    mount_get(
        &s,
        &storage(&format!("{BASE}/0.9.4")),
        200,
        folder(&[("myapp-0.9.4-x64.tar.gz", false)]),
    )
    .await;
    mount_get(
        &s,
        &storage(&format!("{BASE}/0.9.3")),
        200,
        folder(&[
            ("myapp-0.9.3-x64.zip", false),
            ("myapp-0.9.3-x64.tar.gz", false),
        ]),
    )
    .await;
    mount_get(
        &s,
        &storage(&format!("{BASE}/0.9.3/myapp-0.9.3-x64.zip")),
        200,
        file("myapp-0.9.3-x64.zip", 42, "cc"),
    )
    .await;

    let v = core
        .latest_version(REPO, BASE, false, Some("myapp-*-x64.zip"))
        .await
        .unwrap();
    assert_eq!(v.version, "0.9.3");
    assert_eq!(v.source, VersionSource::Folders);
    assert_eq!(v.files[0].size, Some(42));
    assert!(v.note.unwrap().contains("1 newer"));
}

#[tokio::test]
async fn download_link_by_path() {
    let (s, core) = setup().await;
    let p = format!("{BASE}/0.9.3/myapp-0.9.3-x64.zip");
    mount_get(
        &s,
        &storage(&p),
        200,
        file("myapp-0.9.3-x64.zip", 187739651, "dd"),
    )
    .await;

    let d = core
        .download_link(REPO, Some(&format!("/{p}")), None)
        .await
        .unwrap();
    assert_eq!(d.size, Some(187739651));
    assert_eq!(d.sha256.as_deref(), Some("dd"));
    assert!(!d.url.contains(":443"));
    assert!(d.curl.contains("$JFROG_ACCESS_TOKEN") && !d.curl.contains(TOKEN));
}

#[tokio::test]
async fn download_link_by_ambiguous_name_lists_candidates() {
    let (s, core) = setup().await;
    let hit = |v: &str| json!({"uri": format!("{}/artifactory/api/storage/{REPO}/{BASE}/{v}/myapp-{v}-x64.zip", s.uri())});
    Mock::given(method("GET"))
        .and(path("/artifactory/api/search/artifact"))
        .and(query_param("name", "myapp-*-x64.zip"))
        .and(query_param("repos", REPO))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"results": [hit("0.9.3"), hit("0.10.0-rc.23")]})),
        )
        .mount(&s)
        .await;

    match core
        .download_link(REPO, None, Some("myapp-*-x64.zip"))
        .await
    {
        Err(CoreError::Ambiguous { candidates, .. }) => assert_eq!(
            candidates[0],
            "com/example/myapp/0.10.0-rc.23/myapp-0.10.0-rc.23-x64.zip"
        ),
        other => panic!("expected Ambiguous, got {other:?}"),
    }
}

#[tokio::test]
async fn search_filters_to_allowed_repos() {
    let (s, core) = setup().await;
    Mock::given(method("GET"))
        .and(path("/artifactory/api/search/artifact"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"results": [
            {"uri": format!("{}/artifactory/api/storage/{REPO}/a/x.zip", s.uri())},
            {"uri": format!("{}/artifactory/api/storage/secret-repo/a/x.zip", s.uri())}
        ]})))
        .mount(&s)
        .await;

    let r = core.search("x.zip", None, None).await.unwrap();
    assert_eq!(r.hits.len(), 1);
    assert_eq!(r.hits[0].repo, REPO);
    assert_eq!(r.repos, [REPO, "other-repo"]);
}

#[tokio::test]
async fn guard_blocks_before_any_request() {
    let (s, core) = setup().await;
    assert!(matches!(
        core.list_folder("secret-repo", "", false, false, None)
            .await,
        Err(CoreError::RepoNotAllowed { .. })
    ));
    assert!(matches!(
        core.file_info(REPO, "a/../../etc").await,
        Err(CoreError::BadInput(_))
    ));
    assert!(matches!(
        core.search("x", Some(&["secret-repo".into()]), None).await,
        Err(CoreError::RepoNotAllowed { .. })
    ));
    assert!(s.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn auth_and_not_found_errors() {
    let (s, core) = setup().await;
    Mock::given(method("GET"))
        .and(path(storage("denied")))
        .respond_with(ResponseTemplate::new(401))
        .mount(&s)
        .await;

    let e = core
        .list_folder(REPO, "denied", false, false, None)
        .await
        .unwrap_err();
    assert!(matches!(e, CoreError::Unauthorized { status: 401 }));
    assert!(!e.to_string().contains(TOKEN));
    assert!(matches!(
        core.list_folder(REPO, "missing", false, false, None).await,
        Err(CoreError::NotFound(_))
    ));
}

#[tokio::test]
async fn file_info_on_folder_is_rejected() {
    let (s, core) = setup().await;
    mount_get(&s, &storage(BASE), 200, folder(&[("0.9.3", true)])).await;
    assert!(matches!(
        core.file_info(REPO, BASE).await,
        Err(CoreError::BadInput(_))
    ));
}

/// Read-only checks against the real instance from the OS environment.
/// Needs JFROG_* plus JF_TEST_BASE (folder with one sub-folder per version)
/// and JF_TEST_PATTERN (file pattern, e.g. "myapp-*-x64.zip").
/// Run with: cargo test -p jfrog-core --test api -- --ignored --nocapture
#[tokio::test]
#[ignore = "needs JFROG_* env and network"]
async fn live_instance() {
    let core = Core::new(Config::from_env().expect("JFROG_* env")).unwrap();
    let st = core.status().await.unwrap();
    println!("status: {st:?}");
    let repo = st.allowed_repos[0].clone();
    let base = std::env::var("JF_TEST_BASE").expect("JF_TEST_BASE");
    let pattern = std::env::var("JF_TEST_PATTERN").expect("JF_TEST_PATTERN");
    let v = core
        .latest_version(&repo, &base, false, Some(&pattern))
        .await
        .unwrap();
    println!(
        "latest stable x64 zip: {} via {:?} -> {:?}",
        v.version,
        v.source,
        v.files.iter().map(|f| &f.name).collect::<Vec<_>>()
    );
    let d = core
        .download_link(&repo, Some(&v.files[0].path), None)
        .await
        .unwrap();
    println!(
        "download: {} size={:?} sha256={:?}",
        d.url, d.size, d.sha256
    );
    assert_eq!(
        d.sha256, v.files[0].sha256,
        "manifest sha256 must match Artifactory checksum"
    );
}
