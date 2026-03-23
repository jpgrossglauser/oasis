//! # oasis-types
//!
//! DEMP spec-aligned types (DEMP-SPEC v0.6.0) shared across all OASIS crates.
//! Every type in this crate maps directly to a normative definition in the spec.

pub mod alert;
pub mod cdm;
pub mod device;
pub mod entity;
pub mod federation;
pub mod geo;
pub mod network;
pub mod sim;
pub mod sis;
pub mod trust;
pub mod zone;

// Re-export the most commonly used types at the crate root.
pub use alert::{AlertLevel, AlertPropagation, AlertStatus};
pub use cdm::{CdmOutcome, CdmVote};
pub use device::DeviceMode;
pub use entity::EntityRole;
pub use geo::GeoGeometry;
pub use network::NetworkScope;
pub use sis::{Availability, Connectivity};
pub use trust::{CertificationRef, CertificationStatus, IdentityRef, IdentityStatus, Trust};
pub use zone::{HubVisibility, ZoneMobility, ZoneType};
