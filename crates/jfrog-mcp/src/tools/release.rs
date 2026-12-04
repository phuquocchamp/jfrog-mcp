use jfrog_core::{DownloadLink, LatestVersion};
use rmcp::{Json, handler::server::wrapper::Parameters, tool, tool_router};

use crate::{
    error::ToolFailure,
    params::{DownloadLinkParams, LatestVersionParams},
    server::JfServer,
};

#[tool_router(router = release_router, vis = "pub(crate)")]
impl JfServer {
    #[tool(
        description = "Newest release under a folder that holds one sub-folder per version. Reads the release manifest \
(latest.json, latest-rc.json) when present, otherwise sorts version folders by semver. Pre-releases are excluded unless \
include_prerelease is true. With file_pattern, returns that version's matching files with URL, size and sha256.",
        annotations(
            title = "Latest version",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_latest_version(
        &self,
        Parameters(p): Parameters<LatestVersionParams>,
    ) -> Result<Json<LatestVersion>, ToolFailure> {
        Ok(Json(
            self.core
                .latest_version(
                    &p.repo,
                    &p.base_path,
                    p.include_prerelease,
                    p.file_pattern.as_deref(),
                )
                .await?,
        ))
    }

    #[tool(
        description = "Verified download link for one file: URL, size, sha256, last modified and a curl command that \
reads the token from $JFROG_ACCESS_TOKEN. Give `path`, or `name` when it matches exactly one file.",
        annotations(
            title = "Download link",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_download_link(
        &self,
        Parameters(p): Parameters<DownloadLinkParams>,
    ) -> Result<Json<DownloadLink>, ToolFailure> {
        Ok(Json(
            self.core
                .download_link(&p.repo, p.path.as_deref(), p.name.as_deref())
                .await?,
        ))
    }
}
