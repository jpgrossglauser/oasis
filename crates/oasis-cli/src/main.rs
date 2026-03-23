//! # oasis-cli
//!
//! Command-line interface for managing DEMP Safety Information Systems.
//!
//! ## Usage
//!
//! ```
//! oasis-cli login  --url <SIS_URL> --username <USER> --password <PASS>
//! oasis-cli logout
//!
//! oasis-cli zone create --name <NAME> [--visibility public|private] [--access public|invite]
//! oasis-cli zone delete --id <ZONE_ID>
//! oasis-cli zone metadata set --id <ZONE_ID> --type physical|virtual [options]
//! oasis-cli zone metadata get --id <ZONE_ID>
//!
//! oasis-cli entity create --username <USER> --password <PASS>
//! oasis-cli entity add    --id <ENTITY_ID> --zone <ZONE_ID> [--sis-url <REMOTE_SIS>]
//! oasis-cli entity metadata set --id <ENTITY_ID> --role individual|organization|agent
//! oasis-cli entity metadata get --id <ENTITY_ID>
//!
//! oasis-cli device metadata set --id <DEV_ID> --entity <ENTITY_ID> --mode active|passive
//! oasis-cli device metadata get --id <DEV_ID> --entity <ENTITY_ID>
//!
//! oasis-cli alert send --zone <ZONE_ID> --level test|information|warning|emergency \
//!                      --propagation zone|system|federated|open --name <NAME>
//!
//! oasis-cli config show
//! oasis-cli version
//! ```

mod cli;
mod commands;
mod config;
mod output;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{fmt, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    // Load .env file if present — silently ignored if not found.
    dotenvy::dotenv().ok();
    // Initialise logging — controlled by RUST_LOG env var.
    fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .compact()
        .init();

    let cli = cli::Cli::parse();
    commands::dispatch(cli).await
}
