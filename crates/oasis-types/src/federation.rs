//! Federation types — DEMP-SPEC v0.6.0 §Federation
//!
//! A Federation MUST be a structured group of SIS that voluntarily and
//! formally collaborate through explicitly defined agreements.

use serde::{Deserialize, Serialize};

/// CDM vote values — DEMP-SPEC §Consensus Decision-Making/Polling
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CdmVote {
    Yes,
    No,
    Abstain,
}

/// CDM poll outcome — DEMP-SPEC §Consensus Decision-Making
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CdmOutcome {
    Approved,
    Rejected,
    /// Poll repeated due to inconclusive result.
    Repeated,
    /// Deterministic fallback applied — MUST NOT rely on additional polling.
    Fallback,
}
