//! Network types — DEMP-SPEC v0.6.0 §Network

use serde::{Deserialize, Serialize};

/// Network scope — DEMP-SPEC §Network/Scope
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NetworkScope {
    Wan,
    Lan,
    Vpn,
    /// Ad hoc / mesh / P2P network.
    #[serde(rename = "adhoc")]
    AdHoc,
}
