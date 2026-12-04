//! `jfrog-mcp`: MCP server over stdio for read-only JFrog Artifactory access.
//!
//! stdout carries JSON-RPC only; all logs go to stderr.

mod error;
mod params;
mod server;
mod tools;

use std::{process::ExitCode, sync::Arc};

use jfrog_core::{Config, Core};
use rmcp::{ServiceExt, transport::stdio};
use tracing_subscriber::EnvFilter;

const HELP: &str = "jfrog-mcp: MCP server (stdio) for read-only JFrog Artifactory access

USAGE:
    jfrog-mcp            serve MCP over stdin/stdout
    jfrog-mcp --check    validate JFROG_* env and the token, then exit
    jfrog-mcp --version

ENV:
    JFROG_URL             base URL, e.g. https://artifacts.example.com   (required)
    JFROG_ACCESS_TOKEN    access or identity token                       (required)
    JFROG_ALLOWED_REPOS   comma-separated repository keys                 (required)
    JFROG_TIMEOUT_SECS    HTTP timeout, default 15
    JFROG_MAX_RESULTS     default result limit, default 50
    RUST_LOG              log filter (stderr), default jfrog_mcp=info,jfrog_core=info";

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("jfrog_mcp=info,jfrog_core=info")),
        )
        .init();

    let arg = std::env::args().nth(1);
    match arg.as_deref() {
        Some("-h" | "--help") => {
            eprintln!("{HELP}");
            return ExitCode::SUCCESS;
        }
        Some("-V" | "--version") => {
            eprintln!("jfrog-mcp {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Some("--check") | None => {}
        Some(other) => {
            eprintln!("unknown argument '{other}'\n\n{HELP}");
            return ExitCode::from(2);
        }
    }

    let core = match Config::from_env().and_then(Core::new) {
        Ok(c) => Arc::new(c),
        Err(e) => {
            tracing::error!("{e}");
            eprintln!(
                "jfrog-mcp: {e}\nRun `jfrog-mcp --help` for the required environment variables."
            );
            return ExitCode::FAILURE;
        }
    };

    if arg.as_deref() == Some("--check") {
        return match core.status().await {
            Ok(s) => {
                eprintln!(
                    "ok: {} (Artifactory {}), allowed repos: {}",
                    s.base_url,
                    s.artifactory_version,
                    s.allowed_repos.join(", ")
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("jfrog-mcp: {e}");
                ExitCode::FAILURE
            }
        };
    }

    tracing::info!(base_url = %core.config().base_url, repos = ?core.config().allowed_repos, "starting jfrog-mcp on stdio");
    let service = match server::JfServer::new(core).serve(stdio()).await {
        Ok(s) => s,
        Err(e) => {
            tracing::error!("MCP initialisation failed: {e}");
            return ExitCode::FAILURE;
        }
    };
    match service.waiting().await {
        Ok(reason) => {
            tracing::info!(?reason, "jfrog-mcp stopped");
            ExitCode::SUCCESS
        }
        Err(e) => {
            tracing::error!("jfrog-mcp stopped with error: {e}");
            ExitCode::FAILURE
        }
    }
}
