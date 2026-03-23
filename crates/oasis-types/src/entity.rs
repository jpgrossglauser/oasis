//! Entity types — DEMP-SPEC v0.6.0 §Entity
//!
//! An Entity MUST represent a participant interacting with a SIS.

use serde::{Deserialize, Serialize};

/// Entity role — DEMP-SPEC §Entity/Role
///
/// An Entity MUST be assigned exactly one role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EntityRole {
    /// A single human person acting in an individual capacity.
    #[serde(rename = "oasis.entity.role.individual")]
    Individual,
    /// A structured group acting as a collective participant.
    #[serde(rename = "oasis.entity.role.organization")]
    Organization,
    /// A software-based agent operating autonomously without direct human intervention.
    #[serde(rename = "oasis.entity.role.agent")]
    Agent,
}

impl std::fmt::Display for EntityRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Individual => write!(f, "oasis.entity.role.individual"),
            Self::Organization => write!(f, "oasis.entity.role.organization"),
            Self::Agent => write!(f, "oasis.entity.role.agent"),
        }
    }
}

/// Well-known entity capability tokens.
/// The spec treats capabilities as open strings; these are the normative tokens.
pub mod capabilities {
    pub const ALERT_CREATE: &str = "alert.create";
    pub const ALERT_ACKNOWLEDGE: &str = "alert.acknowledge";
    pub const ALERT_RESPOND: &str = "alert.respond";
    pub const CDM_VOTE: &str = "cdm.vote";
    pub const DEVICE_CONTROL: &str = "device.control";
}
