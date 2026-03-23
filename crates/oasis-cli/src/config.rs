//! Session configuration — persisted as `~/.config/oasis/session.json`.
//!
//! Stores the active SIS URL, access token, user ID and home server.
//! No sensitive credentials are ever stored in plaintext beyond the
//! short-lived Matrix access token returned by the SIS.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const CONFIG_DIR: &str = "oasis";
const SESSION_FILE: &str = "session.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// Full SIS base URL (e.g. `http://sis1.oasis.local:8000`).
    pub sis_url: String,
    /// Matrix access token — short-lived, issued per login.
    pub access_token: String,
    /// Fully-qualified Matrix user ID (e.g. `@root:sis1.oasis.local`).
    pub user_id: String,
    /// Home server domain (e.g. `sis1.oasis.local`).
    pub home_server: String,
    /// Matrix device ID.
    pub device_id: String,
}

impl Session {
    /// Persist the session to disk.
    pub fn save(&self) -> Result<()> {
        let path = session_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating config dir {:?}", parent))?;
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, json)
            .with_context(|| format!("writing session to {:?}", path))?;
        Ok(())
    }

    /// Load the current session from disk.
    pub fn load() -> Result<Self> {
        let path = session_path()?;
        let content = std::fs::read_to_string(&path)
            .with_context(|| {
                format!(
                    "session file not found at {:?} — run `oasis-cli login` first",
                    path
                )
            })?;
        serde_json::from_str(&content).context("parsing session file")
    }

    /// Remove the session file from disk.
    pub fn delete() -> Result<()> {
        let path = session_path()?;
        if path.exists() {
            std::fs::remove_file(&path)
                .with_context(|| format!("removing session file {:?}", path))?;
        }
        Ok(())
    }

}

fn session_path() -> Result<PathBuf> {
    let base = dirs::config_dir()
        .context("cannot determine user config directory")?;
    Ok(base.join(CONFIG_DIR).join(SESSION_FILE))
}
