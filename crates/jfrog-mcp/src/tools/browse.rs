use jfrog_core::{FolderListing, RepoList, ServerStatus};
use rmcp::{Json, handler::server::wrapper::Parameters, tool, tool_router};

use crate::{
    error::ToolFailure,
    params::{ListFolderParams, ListRepositoriesParams},
    server::JfServer,
};

#[tool_router(router = browse_router, vis = "pub(crate)")]
impl JfServer {
    #[tool(
        description = "Check the connection: Artifactory version and the repositories this server may read.",
        annotations(
            title = "Server status",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn server_status(&self) -> Result<Json<ServerStatus>, ToolFailure> {
        Ok(Json(self.core.status().await?))
    }

    #[tool(
        description = "List the allowed repositories, optionally filtered by package type.",
        annotations(
            title = "List repositories",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn list_repositories(
        &self,
        Parameters(p): Parameters<ListRepositoriesParams>,
    ) -> Result<Json<RepoList>, ToolFailure> {
        Ok(Json(
            self.core
                .list_repositories(p.package_type.as_deref())
                .await?,
        ))
    }

    #[tool(
        description = "List a folder in a repository (like the UI tree browser). Version folders come newest first. \
Use deep=true to list all files below the folder with size and sha256.",
        annotations(title = "List folder", read_only_hint = true, open_world_hint = false)
    )]
    async fn list_folder(
        &self,
        Parameters(p): Parameters<ListFolderParams>,
    ) -> Result<Json<FolderListing>, ToolFailure> {
        Ok(Json(
            self.core
                .list_folder(&p.repo, &p.path, p.deep, p.files_only, p.limit)
                .await?,
        ))
    }
}
