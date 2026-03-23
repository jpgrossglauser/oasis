//! Alert types — DEMP-SPEC v0.6.0 §Alert
//!
//! An Alert MUST represent a safety, security or emergency situation managed
//! by a Safety Information System (SIS).

use serde::{Deserialize, Serialize};

/// Alert status — DEMP-SPEC §Alert/Status
///
/// Each Alert MUST have exactly one status reflecting its current state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertStatus {
    /// Alert has been triggered by the SIS.
    Reported,
    /// Response, coordination or mitigation actions are currently being performed.
    Responding,
    /// Situation has been addressed; no further response action required.
    Resolved,
    /// Alert has been dismissed; MUST NOT require further action.
    Rejected,
}

impl std::fmt::Display for AlertStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Reported => write!(f, "reported"),
            Self::Responding => write!(f, "responding"),
            Self::Resolved => write!(f, "resolved"),
            Self::Rejected => write!(f, "rejected"),
        }
    }
}

/// Alert level — DEMP-SPEC §Alert/Level
///
/// The level MUST indicate the escalation tier and define expected response obligations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertLevel {
    /// MUST be used exclusively for testing/training; MUST NOT represent real situations.
    Test,
    /// Intended to convey general information; MUST NOT require action.
    Information,
    /// Represents potential safety issues; MUST require confirmation of reception.
    Warning,
    /// Represents situations requiring immediate intervention.
    Emergency,
}

impl std::fmt::Display for AlertLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Test => write!(f, "test"),
            Self::Information => write!(f, "information"),
            Self::Warning => write!(f, "warning"),
            Self::Emergency => write!(f, "emergency"),
        }
    }
}

/// Alert propagation scope — DEMP-SPEC §Alert
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AlertPropagation {
    /// Affects a specific Safety Zone within a SIS.
    Zone,
    /// Affects all Safety Zones within a SIS.
    System,
    /// Impacts multiple SIS participating in a Federation.
    Federated,
    /// Requires widespread propagation across the DEMP Network.
    Open,
}

impl std::fmt::Display for AlertPropagation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Zone => write!(f, "zone"),
            Self::System => write!(f, "system"),
            Self::Federated => write!(f, "federated"),
            Self::Open => write!(f, "open"),
        }
    }
}
