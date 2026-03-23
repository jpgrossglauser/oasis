//! Built-in scenario: Zone Alert
//!
//! Demonstrates a Zone Alert (DEMP-SPEC §Zone Alert) on a single SIS.
//! Three entities (Alice, Bob, Mallory) are members of Safety Zone Alpha.
//! TestAgent sends a test-level Zone Alert; AlertAgent observes it.
//!
//! Maps to the original OASIS `--test zone` simulation.

use chrono::Utc;
use oasis_types::{
    alert::{AlertLevel, AlertPropagation, AlertStatus},
    entity::EntityRole,
    sim::*,
    zone::{HubVisibility, ZoneMobility, ZoneType},
    network::NetworkScope,
    trust::{CertificationRef, CertificationStatus, IdentityRef, IdentityStatus, Trust},
};

pub fn zone_alert() -> SimulationFile {
    SimulationFile {
        schema: Some("https://demp.dev/sim/data-format-0.1.0-draft.schema.json".into()),
        profile: "https://demp.ch/spec/0.6.0".into(),
        meta: SimMeta {
            id: "oasis-scenario-zone-alert".into(),
            name: "Zone Alert — SIS 1".into(),
            description: Some(
                "A test-level Zone Alert is triggered within Safety Zone Alpha on SIS 1. \
                 Entities Alice, Bob and Mallory are present in the zone."
                    .into(),
            ),
            author: Some("OASIS".into()),
            date_created: Some(Utc::now()),
            date_modified: Some(Utc::now()),
            keywords: vec!["zone".into(), "test".into(), "single-sis".into()],
            start_date: None,
            end_date: None,
        },
        network: SimNetwork::new("net-oasis-local", "OASIS Local Network", NetworkScope::Lan, false),
        nodes: vec![sis1_node()],
        clusters: vec![],
        events: zone_events(),
    }
}

fn sis1_node() -> SimNode {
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
        zones: vec![SimZone {
            type_: ZoneType::Physical,
            id: "zone-alpha".into(),
            name: "Zone Alpha".into(),
            state: Some(ZoneState {
                type_: "oasis.sis.zone.state".into(),
                mobility: Some(ZoneMobility::Static),
                geo: None,
                valid_from: None,
                valid_until: None,
            }),
        }],
        entities: vec![
            entity("entity-alice", "Alice", EntityRole::Individual),
            entity("entity-bob", "Bob", EntityRole::Individual),
            entity("entity-mallory", "Mallory", EntityRole::Individual),
            agent("entity-alertagent", "AlertAgent"),
            agent("entity-testagent", "TestAgent"),
        ],
        devices: vec![],
    }
}

fn zone_events() -> Vec<SimEvent> {
    vec![
        SimEvent {
            id: "evt-001".into(),
            time: "PT0S".into(),
            kind: SimEventKind::Annotation(AnnotationPayload {
                text: "Scenario start: Zone Alpha active on SIS 1.".into(),
                source: None,
                target: None,
                duration: Some("PT2S".into()),
            }),
        },
        SimEvent {
            id: "evt-002".into(),
            time: "PT2S".into(),
            kind: SimEventKind::AlertZone(AlertZonePayload {
                id: "alert-zone-001".into(),
                propagation: AlertPropagation::Zone,
                node: TypedRef::sis("sis-1"),
                zone: TypedRef::zone_physical("zone-alpha"),
                level: AlertLevel::Test,
                status: AlertStatus::Reported,
                name: "Test Zone Alert — Zone Alpha".into(),
                description: Some("Test alert triggered by TestAgent.".into()),
            }),
        },
        SimEvent {
            id: "evt-003".into(),
            time: "PT2S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::entity("entity-testagent"),
                target: TypedRef::sis("sis-1"),
                label: Some("alert.zone".into()),
            }),
        },
        SimEvent {
            id: "evt-004".into(),
            time: "PT3S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::sis("sis-1"),
                target: TypedRef::entity("entity-alertagent"),
                label: Some("alert.zone".into()),
            }),
        },
        SimEvent {
            id: "evt-005".into(),
            time: "PT5S".into(),
            kind: SimEventKind::AlertUpdate(AlertUpdatePayload {
                alert: TypedRef::alert("alert-zone-001"),
                propagation: None,
                level: None,
                status: Some(AlertStatus::Responding),
            }),
        },
        SimEvent {
            id: "evt-006".into(),
            time: "PT8S".into(),
            kind: SimEventKind::AlertUpdate(AlertUpdatePayload {
                alert: TypedRef::alert("alert-zone-001"),
                propagation: None,
                level: None,
                status: Some(AlertStatus::Resolved),
            }),
        },
        SimEvent {
            id: "evt-007".into(),
            time: "PT8S".into(),
            kind: SimEventKind::Annotation(AnnotationPayload {
                text: "Zone Alert resolved. Scenario complete.".into(),
                source: None,
                target: None,
                duration: None,
            }),
        },
    ]
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn entity(id: &str, name: &str, role: EntityRole) -> SimEntity {
    SimEntity {
        type_: "oasis.entity".into(),
        id: id.into(),
        name: name.into(),
        role,
        capabilities: vec![
            "alert.acknowledge".into(),
            "alert.respond".into(),
        ],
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

fn agent(id: &str, name: &str) -> SimEntity {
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
