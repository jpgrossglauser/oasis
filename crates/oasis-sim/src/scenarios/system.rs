//! Built-in scenario: System Alert
//!
//! A System Alert (DEMP-SPEC §System Alert) affects all Safety Zones within
//! a single SIS simultaneously. Three zones (Alpha, Beta, Gamma) and three
//! entities are active on SIS 1.

use chrono::Utc;
use oasis_types::{
    alert::{AlertLevel, AlertPropagation, AlertStatus},
    entity::EntityRole,
    sim::*,
    zone::{HubVisibility, ZoneMobility, ZoneType},
    network::NetworkScope,
    trust::{CertificationRef, CertificationStatus, IdentityRef, IdentityStatus, Trust},
};

pub fn system_alert() -> SimulationFile {
    SimulationFile {
        schema: Some("https://demp.dev/sim/data-format-0.1.0-draft.schema.json".into()),
        profile: "https://demp.ch/spec/0.6.0".into(),
        meta: SimMeta {
            id: "oasis-scenario-system-alert".into(),
            name: "System Alert — SIS 1".into(),
            description: Some(
                "A test-level System Alert is triggered on SIS 1, affecting all three \
                 Safety Zones (Alpha, Beta, Gamma) simultaneously."
                    .into(),
            ),
            author: Some("OASIS".into()),
            date_created: Some(Utc::now()),
            date_modified: Some(Utc::now()),
            keywords: vec!["system".into(), "test".into(), "single-sis".into()],
            start_date: None,
            end_date: None,
        },
        network: SimNetwork::new("net-oasis-local", "OASIS Local Network", NetworkScope::Lan, false),
        nodes: vec![sis1_with_three_zones()],
        clusters: vec![],
        events: system_events(),
    }
}

fn sis1_with_three_zones() -> SimNode {
    SimNode {
        type_: "oasis.sis".into(),
        id: "sis-1".into(),
        name: "SIS 1 (sis1.oasis.local)".into(),
        state: SisState {
            type_: "oasis.sis.state".into(),
            availability: Some(true),
            connectivity: Some(100),
        },
        access: SimHub {
            type_: "oasis.sis.hub".into(),
            visibility: HubVisibility::Private,
        },
        directory: false,
        zones: vec![
            zone("zone-alpha", "Zone Alpha"),
            zone("zone-beta", "Zone Beta"),
            zone("zone-gamma", "Zone Gamma"),
        ],
        entities: vec![
            entity("entity-alice", "Alice"),
            entity("entity-bob", "Bob"),
            entity("entity-mallory", "Mallory"),
            agent_entity("entity-alertagent", "AlertAgent"),
            agent_entity("entity-testagent", "TestAgent"),
        ],
        devices: vec![],
    }
}

fn system_events() -> Vec<SimEvent> {
    vec![
        SimEvent {
            id: "evt-001".into(),
            time: "PT0S".into(),
            kind: SimEventKind::Annotation(AnnotationPayload {
                text: "Three zones active on SIS 1. System Alert will affect all.".into(),
                source: None,
                target: None,
                duration: Some("PT2S".into()),
            }),
        },
        SimEvent {
            id: "evt-002".into(),
            time: "PT2S".into(),
            kind: SimEventKind::AlertSystem(AlertSystemPayload {
                id: "alert-system-001".into(),
                propagation: AlertPropagation::System,
                node: TypedRef::sis("sis-1"),
                level: AlertLevel::Test,
                status: AlertStatus::Reported,
                name: "Test System Alert — All Zones".into(),
                description: Some("Test alert affecting all zones on SIS 1.".into()),
            }),
        },
        SimEvent {
            id: "evt-003".into(),
            time: "PT2S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::entity("entity-testagent"),
                target: TypedRef::sis("sis-1"),
                label: Some("alert.system".into()),
            }),
        },
        // Broadcast to all zones.
        SimEvent {
            id: "evt-004".into(),
            time: "PT3S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::sis("sis-1"),
                target: TypedRef::zone_physical("zone-alpha"),
                label: Some("alert.system".into()),
            }),
        },
        SimEvent {
            id: "evt-005".into(),
            time: "PT3S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::sis("sis-1"),
                target: TypedRef::zone_physical("zone-beta"),
                label: Some("alert.system".into()),
            }),
        },
        SimEvent {
            id: "evt-006".into(),
            time: "PT3S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::sis("sis-1"),
                target: TypedRef::zone_physical("zone-gamma"),
                label: Some("alert.system".into()),
            }),
        },
        SimEvent {
            id: "evt-007".into(),
            time: "PT7S".into(),
            kind: SimEventKind::AlertUpdate(AlertUpdatePayload {
                alert: TypedRef::alert("alert-system-001"),
                propagation: None,
                level: None,
                status: Some(AlertStatus::Resolved),
            }),
        },
        SimEvent {
            id: "evt-008".into(),
            time: "PT7S".into(),
            kind: SimEventKind::Annotation(AnnotationPayload {
                text: "System Alert resolved across all zones.".into(),
                source: None,
                target: None,
                duration: None,
            }),
        },
    ]
}

fn zone(id: &str, name: &str) -> SimZone {
    SimZone {
        type_: ZoneType::Physical,
        id: id.into(),
        name: name.into(),
        state: Some(ZoneState {
            type_: "oasis.sis.zone.state".into(),
            mobility: Some(ZoneMobility::Static),
            geo: None,
            valid_from: None,
            valid_until: None,
        }),
    }
}

fn entity(id: &str, name: &str) -> SimEntity {
    SimEntity {
        type_: "oasis.entity".into(),
        id: id.into(),
        name: name.into(),
        role: EntityRole::Individual,
        capabilities: vec!["alert.acknowledge".into(), "alert.respond".into()],
        state: Some(EntityState {
            type_: "oasis.entity.state".into(),
            availability: Some(true),
            trust: Some(Trust {
                certification: Some(CertificationRef::new(CertificationStatus::Issued)),
                identity: Some(IdentityRef::new(IdentityStatus::Tofu)),
            }),
        }),
    }
}

fn agent_entity(id: &str, name: &str) -> SimEntity {
    SimEntity {
        type_: "oasis.entity".into(),
        id: id.into(),
        name: name.into(),
        role: EntityRole::Agent,
        capabilities: vec![
            "alert.create".into(),
            "alert.acknowledge".into(),
            "alert.respond".into(),
            "cdm.vote".into(),
        ],
        state: Some(EntityState {
            type_: "oasis.entity.state".into(),
            availability: Some(true),
            trust: Some(Trust {
                certification: Some(CertificationRef::new(CertificationStatus::Issued)),
                identity: Some(IdentityRef::new(IdentityStatus::Explicit)),
            }),
        }),
    }
}
