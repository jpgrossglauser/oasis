//! Device types — DEMP-SPEC v0.6.0 §Device
//!
//! A Device MUST be able to communicate with a SIS on behalf of an Entity.

use serde::{Deserialize, Serialize};

/// Device mode — DEMP-SPEC §Device/Mode
///
/// A Device MUST operate in either Active or Passive mode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceMode {
    /// MAY change its operational state in response to an Entity request.
    Active,
    /// MUST NOT change its operational state in response to any Entity request.
    Passive,
}

impl std::fmt::Display for DeviceMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::Passive => write!(f, "passive"),
        }
    }
}
