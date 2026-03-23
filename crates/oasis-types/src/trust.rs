//! Trust types — DEMP-SPEC v0.6.0 §Security and Trust
//!
//! Covers Certification status and Identity binding methods.

use serde::{Deserialize, Serialize};

/// Certification status — DEMP-SPEC §Certification/Framework
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CertificationStatus {
    Issued,
    Expired,
    Suspended,
    Revoked,
}

/// Identity binding method — DEMP-SPEC §Identity/Binding
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityStatus {
    /// Accepted on first encounter; trusted as long as continuity is maintained.
    Tofu,
    /// Bound through an explicit, trusted verification process.
    Explicit,
    /// Bound through delegation by another trusted party.
    Delegated,
    /// Claimed without prior verification; MUST be treated as unverified.
    SelfAsserted,
}

/// Trust context grouping certification and identity for an entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trust {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certification: Option<CertificationRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<IdentityRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CertificationRef {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.certification"
    pub status: CertificationStatus,
}

impl CertificationRef {
    pub fn new(status: CertificationStatus) -> Self {
        Self {
            type_: "oasis.certification".into(),
            status,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityRef {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.identity"
    pub status: IdentityStatus,
}

impl IdentityRef {
    pub fn new(status: IdentityStatus) -> Self {
        Self {
            type_: "oasis.identity".into(),
            status,
        }
    }
}
