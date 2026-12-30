//! MCP server (stdio) exposing the CMS content and tags as tools.
//!
//! Uses the same env as `content_backend` (BACKEND_MODE, DATABASE_URL, ...).
//! There is no login here: whoever can start this process can edit content.

mod server;
mod types;

use anyhow::Context;
use content_backend::{Backend, BackendMode, config::Config};
use rmcp::{ServiceExt, transport::stdio};

use server::ContentMcp;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // stdout carries the MCP protocol, so logs must go to stderr.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let cfg = Config::from_env();
    let backend = Backend::new(BackendMode::parse(&cfg.backend_mode), cfg.supabase_config());

    let service = ContentMcp::new(backend)
        .serve(stdio())
        .await
        .context("mcp handshake failed")?;
    service.waiting().await?;
    Ok(())
}
