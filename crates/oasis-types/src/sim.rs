//! DEMP-SIM data format types — v0.1.0-draft
//!
//! Faithful Rust representation of the DEMP-SIM Simulation File format.
//! A Simulation File declares:
//!   - static DEMP Network topology (nodes, clusters, zones, entities, devices)
//!   - a time-ordered sequence of events the simulator replays
//!
//! Spec: demp-sim-data-format.md v0.1.0-draft

use crate::{
    alert::{AlertLevel, AlertPropagation, AlertStatus},
    cdm::{CdmOutcome, CdmVote},
    device::DeviceMode,
    entity::EntityRole,
    geo::GeoGeometry,
    network::NetworkScope,
    trust::Trust,
    zone::{HubVisibility, ZoneMobility, ZoneType},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ─── Root ────────────────────────────────────────────────────────────────────

/// Root simulation file object — DEMP-SIM data format §Root Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationFile {
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,

    /// URL of the DEMP-SPEC version this file targets.
    pub profile: String,

    pub meta: SimMeta,
    pub network: SimNetwork,
    pub nodes: Vec<SimNode>,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clusters: Vec<SimCluster>,

    pub events: Vec<SimEvent>,
}

// ─── Meta ────────────────────────────────────────────────────────────────────

/// Scenario metadata — DEMP-SIM §meta Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimMeta {
    pub id: String,
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,

    #[serde(rename = "dateCreated", skip_serializing_if = "Option::is_none")]
    pub date_created: Option<DateTime<Utc>>,

    #[serde(rename = "dateModified", skip_serializing_if = "Option::is_none")]
    pub date_modified: Option<DateTime<Utc>>,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,

    #[serde(rename = "startDate", skip_serializing_if = "Option::is_none")]
    pub start_date: Option<DateTime<Utc>>,

    #[serde(rename = "endDate", skip_serializing_if = "Option::is_none")]
    pub end_date: Option<DateTime<Utc>>,
}

// ─── Network ─────────────────────────────────────────────────────────────────

/// DEMP Network descriptor — DEMP-SIM §network Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimNetwork {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.network"

    pub id: String,
    pub name: String,
    pub scope: NetworkScope,

    #[serde(default)]
    pub discovery: bool,
}

impl SimNetwork {
    pub fn new(id: &str, name: &str, scope: NetworkScope, discovery: bool) -> Self {
        Self {
            type_: "oasis.network".into(),
            id: id.into(),
            name: name.into(),
            scope,
            discovery,
        }
    }
}

// ─── Node / SIS ──────────────────────────────────────────────────────────────

/// SIS node — DEMP-SIM §nodes Array element
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimNode {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.sis"

    pub id: String,
    pub name: String,
    pub state: SisState,
    pub access: SimHub,

    #[serde(default)]
    pub directory: bool,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub zones: Vec<SimZone>,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<SimEntity>,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devices: Vec<SimDevice>,
}

impl SimNode {
    pub fn new(id: &str, name: &str) -> Self {
        Self {
            type_: "oasis.sis".into(),
            id: id.into(),
            name: name.into(),
            state: SisState::default(),
            access: SimHub { type_: "oasis.sis.hub".into(), visibility: HubVisibility::Public },
            directory: false,
            zones: vec![],
            entities: vec![],
            devices: vec![],
        }
    }
}

/// SIS runtime state — DEMP-SIM §sis.state Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SisState {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.sis.state"

    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<bool>,

    /// Network connectivity quality 0–100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connectivity: Option<u8>,
}

impl Default for SisState {
    fn default() -> Self {
        Self {
            type_: "oasis.sis.state".into(),
            availability: Some(true),
            connectivity: Some(100),
        }
    }
}

/// Hub access descriptor — DEMP-SIM §hub Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimHub {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.sis.hub"
    pub visibility: HubVisibility,
}

// ─── Zone ────────────────────────────────────────────────────────────────────

/// Safety Zone — DEMP-SIM §zone Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimZone {
    #[serde(rename = "type")]
    pub type_: ZoneType,

    pub id: String,
    pub name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<ZoneState>,
}

/// Zone runtime state — DEMP-SIM §zone.state Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneState {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.sis.zone.state"

    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobility: Option<ZoneMobility>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub geo: Option<GeoGeometry>,

    #[serde(rename = "validFrom", skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<DateTime<Utc>>,

    #[serde(rename = "validUntil", skip_serializing_if = "Option::is_none")]
    pub valid_until: Option<DateTime<Utc>>,
}

impl ZoneState {
    pub fn new() -> Self {
        Self {
            type_: "oasis.sis.zone.state".into(),
            mobility: None,
            geo: None,
            valid_from: None,
            valid_until: None,
        }
    }
}

// ─── Entity ──────────────────────────────────────────────────────────────────

/// Entity — DEMP-SIM §entity Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimEntity {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.entity"

    pub id: String,
    pub name: String,
    pub role: EntityRole,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capabilities: Vec<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<EntityState>,
}

/// Entity runtime state — DEMP-SIM §entity.state Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityState {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.entity.state"

    #[serde(skip_serializing_if = "Option::is_none")]
    pub availability: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust: Option<Trust>,
}

impl EntityState {
    pub fn new() -> Self {
        Self {
            type_: "oasis.entity.state".into(),
            availability: None,
            trust: None,
        }
    }
}

// ─── Device ──────────────────────────────────────────────────────────────────

/// Device — DEMP-SIM §device Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimDevice {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.device"

    pub id: String,
    pub name: String,
    pub owner: TypedRef,
    pub mode: DeviceMode,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<DeviceState>,
}

/// Device runtime state — DEMP-SIM §device.state Object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceState {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.device.state"

    /// Signal quality 0–100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connectivity: Option<u8>,

    /// Battery level 0–100. Omit for non-battery devices.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery: Option<u8>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub geo: Option<GeoGeometry>,
}

// ─── Cluster / Federation ────────────────────────────────────────────────────

/// Federation cluster — DEMP-SIM §clusters Array element
///
/// Participants MAY be SIS nodes or other federations (hierarchical federation).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimCluster {
    #[serde(rename = "type")]
    pub type_: String, // always "oasis.federation"

    pub id: String,
    pub name: String,

    /// Typed references — may be oasis.sis or oasis.federation.
    pub participants: Vec<TypedRef>,
}

// ─── Typed Reference ─────────────────────────────────────────────────────────

/// Generic typed reference used throughout payloads.
///
/// The `type` field carries the full `oasis.*` namespace string.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypedRef {
    #[serde(rename = "type")]
    pub type_: String,
    pub id: String,
}

impl TypedRef {
    pub fn sis(id: &str) -> Self {
        Self { type_: "oasis.sis".into(), id: id.into() }
    }
    pub fn federation(id: &str) -> Self {
        Self { type_: "oasis.federation".into(), id: id.into() }
    }
    pub fn zone_physical(id: &str) -> Self {
        Self { type_: "oasis.sis.zone.physical".into(), id: id.into() }
    }
    pub fn zone_virtual(id: &str) -> Self {
        Self { type_: "oasis.sis.zone.virtual".into(), id: id.into() }
    }
    pub fn entity(id: &str) -> Self {
        Self { type_: "oasis.entity".into(), id: id.into() }
    }
    pub fn device(id: &str) -> Self {
        Self { type_: "oasis.device".into(), id: id.into() }
    }
    pub fn alert(id: &str) -> Self {
        Self { type_: "oasis.alert".into(), id: id.into() }
    }
    pub fn cdm_poll(id: &str) -> Self {
        Self { type_: "oasis.cdm.poll".into(), id: id.into() }
    }
}

// ─── Events ──────────────────────────────────────────────────────────────────

/// A single simulation event — DEMP-SIM §events Array
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimEvent {
    pub id: String,
    /// ISO 8601 UTC timestamp or ISO 8601 duration offset (e.g. "PT30S", "PT2M").
    pub time: String,
    #[serde(flatten)]
    pub kind: SimEventKind,
}

/// All event types defined in DEMP-SIM §Event Types.
/// Unknown types are preserved as raw JSON per the extensibility rules.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum SimEventKind {
    // ── Alert events ──────────────────────────────────────────────────────────
    #[serde(rename = "alert.zone")]
    AlertZone(AlertZonePayload),

    #[serde(rename = "alert.system")]
    AlertSystem(AlertSystemPayload),

    #[serde(rename = "alert.federated")]
    AlertFederated(AlertFederatedPayload),

    #[serde(rename = "alert.open")]
    AlertOpen(AlertOpenPayload),

    #[serde(rename = "alert.update")]
    AlertUpdate(AlertUpdatePayload),

    // ── State events ──────────────────────────────────────────────────────────
    #[serde(rename = "sis.state")]
    SisState(SisStatePayload),

    #[serde(rename = "zone.state")]
    ZoneState(ZoneStatePayload),

    #[serde(rename = "entity.state")]
    EntityState(EntityStatePayload),

    #[serde(rename = "device.state")]
    DeviceState(DeviceStatePayload),

    // ── Message flow ──────────────────────────────────────────────────────────
    #[serde(rename = "message")]
    Message(MessagePayload),

    // ── CDM ───────────────────────────────────────────────────────────────────
    #[serde(rename = "cdm.poll")]
    CdmPoll(CdmPollPayload),

    #[serde(rename = "cdm.vote")]
    CdmVoteEvent(CdmVotePayload),

    #[serde(rename = "cdm.result")]
    CdmResult(CdmResultPayload),

    // ── Membership ────────────────────────────────────────────────────────────
    #[serde(rename = "membership.join")]
    MembershipJoin(MembershipPayload),

    #[serde(rename = "membership.leave")]
    MembershipLeave(MembershipPayload),

    // ── Annotation ────────────────────────────────────────────────────────────
    #[serde(rename = "annotation")]
    Annotation(AnnotationPayload),

    // ── Unknown / extension ───────────────────────────────────────────────────
    /// Unknown event types are skipped during deserialization.
    /// A future version will preserve them as raw JSON per extensibility rules.
    #[serde(skip)]
    Unknown,
}

// ── Alert payloads ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertZonePayload {
    pub id: String,
    pub propagation: AlertPropagation, // always "zone"
    pub node: TypedRef,
    pub zone: TypedRef,
    pub level: AlertLevel,
    pub status: AlertStatus,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertSystemPayload {
    pub id: String,
    pub propagation: AlertPropagation, // always "system"
    pub node: TypedRef,
    pub level: AlertLevel,
    pub status: AlertStatus,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertFederatedPayload {
    pub id: String,
    pub propagation: AlertPropagation, // always "federated"
    pub node: TypedRef,
    pub cluster: TypedRef,
    pub level: AlertLevel,
    pub status: AlertStatus,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertOpenPayload {
    pub id: String,
    pub propagation: AlertPropagation, // always "open"
    pub node: TypedRef,
    pub level: AlertLevel,
    pub status: AlertStatus,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// At least one of `propagation`, `level`, or `status` MUST be present.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertUpdatePayload {
    pub alert: TypedRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub propagation: Option<PropagationTransition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<AlertLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AlertStatus>,
}

/// Escalation transition — source is current scope, target is new scope.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationTransition {
    pub source: TypedRef,
    pub target: TypedRef,
}

// ── State payloads ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SisStatePayload {
    pub node: TypedRef,
    pub state: SisState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneStatePayload {
    pub zone: TypedRef,
    pub node: TypedRef,
    pub state: ZoneState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityStatePayload {
    pub entity: TypedRef,
    pub node: TypedRef,
    pub state: EntityState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceStatePayload {
    pub device: TypedRef,
    pub node: TypedRef,
    pub state: DeviceState,
}

// ── Message payload ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessagePayload {
    pub source: TypedRef,
    pub target: TypedRef,
    /// Optional display label. Does not create or update state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

// ── CDM payloads ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CdmPollPayload {
    pub id: String,
    pub node: TypedRef,
    pub decision: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<TypedRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quorum: Option<CdmQuorum>,
    pub entities: Vec<TypedRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CdmQuorum {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<f64>,
    /// ISO 8601 duration e.g. "PT2M".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CdmVotePayload {
    pub poll: TypedRef,
    pub entity: TypedRef,
    pub vote: CdmVote,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CdmResultPayload {
    pub poll: TypedRef,
    pub outcome: CdmOutcome,
}

// ── Membership payloads ───────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MembershipPayload {
    pub source: TypedRef,
    pub target: TypedRef,
}

// ── Annotation payload ────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnnotationPayload {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<TypedRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<TypedRef>,
    /// ISO 8601 duration e.g. "PT5S".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
}
