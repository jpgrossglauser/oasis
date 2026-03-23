//! Zone types — DEMP-SPEC v0.6.0 §Safety Zone
//!
//! A Safety Zone MUST be a defined physical or virtual area monitored for
//! safety events and emergency management purposes.

use serde::{Deserialize, Serialize};

/// Zone type discriminator
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoneType {
    /// Physical Zone — MUST be defined by accurate spatial references.
    #[serde(rename = "oasis.sis.zone.physical")]
    Physical,
    /// Virtual Zone — MUST be based on logical boundaries without spatial references.
    #[serde(rename = "oasis.sis.zone.virtual")]
    Virtual,
}

/// Zone mobility — DEMP-SPEC §Safety Zone/Physical Zone/Mobility
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ZoneMobility {
    /// Spatial references remain constant over time.
    Static,
    /// Spatial references may change over time.
    Dynamic,
}

/// Hub visibility — DEMP-SPEC §SIS/Hub/Access Control
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HubVisibility {
    Public,
    Private,
}
