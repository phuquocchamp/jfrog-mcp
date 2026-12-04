use jfrog_core::SearchResult;
use rmcp::{Json, handler::server::wrapper::Parameters, tool, tool_router};

use crate::{error::ToolFailure, params::SearchParams, server::JfServer};

#[tool_router(router = search_router, vis = "pub(crate)")]
impl JfServer {
    #[tool(
        description = "Find files by name with * and ? wildcards in the allowed repositories. Hits come newest version first.",
        annotations(
            title = "Search artifacts",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn search_artifacts(
        &self,
        Parameters(p): Parameters<SearchParams>,
    ) -> Result<Json<SearchResult>, ToolFailure> {
        Ok(Json(
            self.core
                .search(&p.pattern, p.repos.as_deref(), p.limit)
                .await?,
        ))
    }
}
