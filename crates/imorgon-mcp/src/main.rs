mod server;
mod view;

use imorgon_core::config::Config;
use imorgon_core::git::ensure_repo_exists;
use rmcp::{ServiceExt, transport::stdio};
use server::TaskServer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let conf = Config::new();
    ensure_repo_exists(&conf.repo)?;

    let service = TaskServer::new(conf).serve(stdio()).await?;
    service.waiting().await?;

    Ok(())
}
