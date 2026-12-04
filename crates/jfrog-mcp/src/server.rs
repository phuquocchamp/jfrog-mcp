use std::sync::Arc;

use jfrog_core::Core;
use rmcp::{ServerHandler, handler::server::router::tool::ToolRouter, tool_handler};

#[derive(Clone)]
pub struct JfServer {
    pub(crate) core: Arc<Core>,
    tool_router: ToolRouter<Self>,
}

impl JfServer {
    pub fn new(core: Arc<Core>) -> Self {
        Self {
            core,
            tool_router: Self::browse_router() + Self::search_router() + Self::release_router(),
        }
    }
}

#[tool_handler(
    router = self.tool_router,
    name = "jfrog-mcp",
    instructions = "Read-only access to a JFrog Artifactory instance. Only the repositories in the server allowlist (JFROG_ALLOWED_REPOS) are reachable; when a repository is refused, say so and \
that the user can add it to the allowlist, and do not offer commands that work around it. \
To get the newest release of a product, call get_latest_version with the folder that holds one sub-folder per version; \
it reads the published release manifest when there is one. Use get_download_link for a single file's URL, size and sha256. \
Download URLs require authentication: never ask for or print the token; give the returned curl command, which reads $JFROG_ACCESS_TOKEN."
)]
impl ServerHandler for JfServer {}
