//! # oasis-sim
//!
//! OASIS simulation engine.
//!
//! Supports two operating modes:
//!
//! ## File mode  (`--file <path>`)
//! Loads a DEMP-SIM JSON scenario file and replays it against live SIS
//! instances, executing each event in time order.
//!
//! ## Built-in scenarios  (`--scenario <name>`)
//! Runs one of the included test scenarios:
//!   - `zone`      — Zone Alert on SIS 1
//!   - `system`    — System Alert on SIS 1 (all zones)
//!   - `federated` — Federated Alert across SIS 1 + SIS 2
//!   - `open`      — Open Alert propagated across all three SIS
//!
//! ## Usage
//! ```
//! oasis-sim --file    path/to/scenario.json
//! oasis-sim --scenario zone
//! oasis-sim --scenario federated --sis1 http://sis1.oasis.local:8000 \
//!                                 --sis2 http://sis2.oasis.local:8080
//! ```

mod cli;
mod display;
mod engine;
mod scenarios;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::{fmt, EnvFilter};

#[tokio::main]
async fn main() -> Result<()> {
    // Load .env file if present — silently ignored if not found.
    dotenvy::dotenv().ok();
    fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .compact()
        .init();

    let args = cli::SimArgs::parse();
    engine::run(args).await
}
