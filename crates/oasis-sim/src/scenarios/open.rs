//! Built-in scenario: Open Alert
//!
//! An Open Alert (DEMP-SPEC §Open Alert) originates on SIS 1 and propagates
//! via the chain SIS 1 → SIS 2 → SIS 3, demonstrating the six-degrees-of-
//! separation propagation model described in the spec.
//!
//! Each SIS independently decides whether to forward the alert per its
//! Open Alert Policy (OAP). In this scenario all three forward it.

use chrono::Utc;
use oasis_types::{
    alert::{AlertLevel, AlertPropagation, AlertStatus},
    entity::EntityRole,
    sim::*,
    zone::{HubVisibility, ZoneMobility, ZoneType},
    network::NetworkScope,
    trust::{CertificationRef, CertificationStatus, IdentityRef, IdentityStatus, Trust},
};

pub fn open_alert() -> SimulationFile {
    SimulationFile {
        schema: Some("https://demp.dev/sim/data-format-0.1.0-draft.schema.json".into()),
        profile: "https://demp.ch/spec/0.6.0".into(),
        meta: SimMeta {
            id: "oasis-scenario-open-alert".into(),
            name: "Open Alert — SIS 1 → SIS 2 → SIS 3".into(),
            description: Some(
                "An Open Alert originates on SIS 1 and propagates through the \
                 OASIS network to SIS 2 (via federation) and onward to SIS 3 \
                 (third-party SIS). Demonstrates the six-degrees propagation model."
                    .into(),
            ),
            author: Some("OASIS".into()),
            date_created: Some(Utc::now()),
            date_modified: Some(Utc::now()),
            keywords: vec!["open-alert".into(), "propagation".into(), "multi-sis".into()],
            start_date: None,
            end_date: None,
        },
        network: SimNetwork::new("net-oasis-local", "OASIS Local Network", NetworkScope::Lan, false),
        nodes: vec![sis1(), sis2(), sis3()],
        clusters: vec![fed_12()],
        events: open_events(),
    }
}

fn sis1() -> SimNode {
    sis_node("sis-1", "SIS 1 (sis1.oasis.local)", "zone-alpha", "Zone Alpha", vec![
        agent_entity("entity-alertagent-1", "AlertAgent@SIS1"),
        agent_entity("entity-testagent-1", "TestAgent@SIS1"),
        individual("entity-alice", "Alice"),
    ])
}

fn sis2() -> SimNode {
    sis_node("sis-2", "SIS 2 (sis2.oasis.local)", "zone-beta", "Zone Beta", vec![
        agent_entity("entity-alertagent-2", "AlertAgent@SIS2"),
        individual("entity-bob", "Bob"),
    ])
}

fn sis3() -> SimNode {
    sis_node("sis-3", "SIS 3 (sis3.oasis.local)", "zone-gamma", "Zone Gamma", vec![
        agent_entity("entity-alertagent-3", "AlertAgent@SIS3"),
        individual("entity-mallory", "Mallory"),
    ])
}

fn fed_12() -> SimCluster {
    SimCluster {
        type_: "oasis.federation".into(),
        id: "fed-12".into(),
        name: "OASIS Federation (SIS 1 + SIS 2)".into(),
        participants: vec![TypedRef::sis("sis-1"), TypedRef::sis("sis-2")],
    }
}

fn open_events() -> Vec<SimEvent> {
    vec![
        SimEvent {
            id: "evt-001".into(),
            time: "PT0S".into(),
            kind: SimEventKind::Annotation(AnnotationPayload {
                text: "Network topology: SIS 1 ↔ SIS 2 (federated); SIS 2 → SIS 3 (third-party).".into(),
                source: None, target: None, duration: Some("PT2S".into()),
            }),
        },
        // Zone Alert originates on SIS 1.
        SimEvent {
            id: "evt-002".into(),
            time: "PT2S".into(),
            kind: SimEventKind::AlertZone(AlertZonePayload {
                id: "alert-open-origin".into(),
                propagation: AlertPropagation::Zone,
                node: TypedRef::sis("sis-1"),
                zone: TypedRef::zone_physical("zone-alpha"),
                level: AlertLevel::Test,
                status: AlertStatus::Reported,
                name: "Initial Test Alert — Zone Alpha".into(),
                description: Some("Origin event before open alert escalation.".into()),
            }),
        },
        // SIS 1 issues Open Alert.
        SimEvent {
            id: "evt-003".into(),
            time: "PT4S".into(),
            kind: SimEventKind::AlertOpen(AlertOpenPayload {
                id: "alert-open-001".into(),
                propagation: AlertPropagation::Open,
                node: TypedRef::sis("sis-1"),
                level: AlertLevel::Test,
                status: AlertStatus::Reported,
                name: "Open Alert — OASIS Network".into(),
                description: Some(
                    "Open alert propagated across the OASIS network per OAP.".into(),
                ),
            }),
        },
        // SIS 1 forwards to SIS 2 (federated member).
        SimEvent {
            id: "evt-004".into(),
            time: "PT5S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::sis("sis-1"),
                target: TypedRef::sis("sis-2"),
                label: Some("alert.open".into()),
            }),
        },
        // SIS 2 receives and forwards to SIS 3 (third-party).
        SimEvent {
            id: "evt-005".into(),
            time: "PT6S".into(),
            kind: SimEventKind::MembershipJoin(MembershipPayload {
                source: TypedRef::sis("sis-3"),
                target: TypedRef::federation("fed-12"),
            }),
        },
        SimEvent {
            id: "evt-006".into(),
            time: "PT7S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::sis("sis-2"),
                target: TypedRef::sis("sis-3"),
                label: Some("alert.open".into()),
            }),
        },
        SimEvent {
            id: "evt-007".into(),
            time: "PT8S".into(),
            kind: SimEventKind::Annotation(AnnotationPayload {
                text: "Open Alert reached SIS 3. Per OAP, SIS 3 may propagate further.".into(),
                source: Some(TypedRef::sis("sis-3")),
                target: None,
                duration: Some("PT3S".into()),
            }),
        },
        // AlertAgent on SIS 2 joins Zone Alpha on SIS 1 (cross-SIS observer).
        SimEvent {
            id: "evt-008".into(),
            time: "PT5S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::entity("entity-alertagent-2"),
                target: TypedRef::sis("sis-1"),
                label: Some("auth.request".into()),
            }),
        },
        SimEvent {
            id: "evt-009".into(),
            time: "PT10S".into(),
            kind: SimEventKind::AlertUpdate(AlertUpdatePayload {
                alert: TypedRef::alert("alert-open-001"),
                propagation: None,
                level: None,
                status: Some(AlertStatus::Responding),
            }),
        },
        SimEvent {
            id: "evt-010".into(),
            time: "PT14S".into(),
            kind: SimEventKind::AlertUpdate(AlertUpdatePayload {
                alert: TypedRef::alert("alert-open-001"),
                propagation: None,
                level: None,
                status: Some(AlertStatus::Resolved),
            }),
        },
        SimEvent {
            id: "evt-011".into(),
            time: "PT14S".into(),
            kind: SimEventKind::Annotation(AnnotationPayload {
                text: "Open Alert resolved. All three SIS received the alert.".into(),
                source: None, target: None, duration: None,
            }),
        },
    ]
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn sis_node(id: &str, name: &str, zone_id: &str, zone_name: &str, entities: Vec<SimEntity>) -> SimNode {
    SimNode {
        type_: "oasis.sis".into(),
        id: id.into(),
        name: name.into(),
        state: SisState { type_: "oasis.sis.state".into(), availability: Some(true), connectivity: Some(100) },
        access: SimHub { type_: "oasis.sis.hub".into(), visibility: HubVisibility::Private },
        directory: false,
        zones: vec![SimZone {
            type_: ZoneType::Physical,
            id: zone_id.into(),
            name: zone_name.into(),
            state: Some(ZoneState {
                type_: "oasis.sis.zone.state".into(),
                mobility: Some(ZoneMobility::Static),
                geo: None, valid_from: None, valid_until: None,
            }),
        }],
        entities,
        devices: vec![],
    }
}

fn individual(id: &str, name: &str) -> SimEntity {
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
