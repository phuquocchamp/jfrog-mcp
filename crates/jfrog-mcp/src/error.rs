//! Map core errors onto MCP results.

use jfrog_core::CoreError;
use rmcp::{
    ErrorData,
    handler::server::tool::IntoCallToolResult,
    model::{CallToolResponse, CallToolResult, ContentBlock},
};

/// Error branch of every tool.
///
/// Errors the caller can fix (bad repo, bad path, not found, ambiguous name,
/// rejected token) become tool results with `isError: true`, so the model reads
/// the message and can retry. Transport and server failures become protocol errors.
#[derive(Debug)]
pub enum ToolFailure {
    User(String),
    Protocol(ErrorData),
}

impl From<CoreError> for ToolFailure {
    fn from(e: CoreError) -> Self {
        tracing::warn!(error = %e, "tool failed");
        if e.is_user_error() {
            Self::User(e.to_string())
        } else {
            Self::Protocol(ErrorData::internal_error(e.to_string(), None))
        }
    }
}

impl IntoCallToolResult for ToolFailure {
    fn into_call_tool_result(self) -> Result<CallToolResponse, ErrorData> {
        match self {
            Self::User(msg) => Ok(CallToolResult::error(vec![ContentBlock::text(msg)]).into()),
            Self::Protocol(e) => Err(e),
        }
    }
}
