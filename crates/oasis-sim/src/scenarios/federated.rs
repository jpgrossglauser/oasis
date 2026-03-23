//! Built-in scenario: Federated Alert
//!
//! A Zone Alert on SIS 1 escalates to a Federated Alert (DEMP-SPEC §Federated Alert)
//! across two SIS nodes in a federation. A CDM poll approves the escalation.
//!
//! Topology:
//!   SIS 1 — Zone Alpha (Alice + AlertAgent)
//!   SIS 2 — Zone Beta  (Bob   + AlertAgent)
//!   Federation: fed-oasis (SIS 1 + SIS 2)

use chrono::Utc;
use oasis_types::{
    alert::{AlertLevel, AlertPropagation, AlertStatus},
    cdm::{CdmOutcome, CdmVote},
    entity::EntityRole,
    sim::*,
    zone::{HubVisibility, ZoneMobility, ZoneType},
    network::NetworkScope,
    trust::{CertificationRef, CertificationStatus, IdentityRef, IdentityStatus, Trust},
};

pub fn federated_alert() -> SimulationFile {
    SimulationFile {
        schema: Some("https://demp.dev/sim/data-format-0.1.0-draft.schema.json".into()),
        profile: "https://demp.ch/spec/0.6.0".into(),
        meta: SimMeta {
            id: "oasis-scenario-federated-alert".into(),
            name: "Federated Alert — SIS 1 + SIS 2".into(),
            description: Some(
                "A Zone Alert on SIS 1 escalates via CDM to a Federated Alert \
                 propagated across the two-SIS federation."
                    .into(),
            ),
            author: Some("OASIS".into()),
            date_created: Some(Utc::now()),
            date_modified: Some(Utc::now()),
            keywords: vec!["federated".into(), "cdm".into(), "escalation".into()],
            start_date: None,
            end_date: None,
        },
        network: SimNetwork::new("net-oasis-local", "OASIS Local Network", NetworkScope::Lan, false),
        nodes: vec![sis1(), sis2()],
        clusters: vec![federation()],
        events: federated_events(),
    }
}

fn sis1() -> SimNode {
    SimNode {
        type_: "oasis.sis".into(),
        id: "sis-1".into(),
        name: "SIS 1 (sis1.oasis.local)".into(),
        state: SisState { type_: "oasis.sis.state".into(), availability: Some(true), connectivity: Some(100) },
        access: SimHub { type_: "oasis.sis.hub".into(), visibility: HubVisibility::Private },
        directory: false,
        zones: vec![SimZone {
            type_: ZoneType::Physical,
            id: "zone-alpha".into(),
            name: "Zone Alpha".into(),
            state: Some(ZoneState {
                type_: "oasis.sis.zone.state".into(),
                mobility: Some(ZoneMobility::Static),
                geo: None, valid_from: None, valid_until: None,
            }),
        }],
        entities: vec![
            individual("entity-alice", "Alice"),
            agent_entity("entity-alertagent-1", "AlertAgent@SIS1"),
            agent_entity("entity-testagent-1", "TestAgent@SIS1"),
        ],
        devices: vec![],
    }
}

fn sis2() -> SimNode {
    SimNode {
        type_: "oasis.sis".into(),
        id: "sis-2".into(),
        name: "SIS 2 (sis2.oasis.local)".into(),
        state: SisState { type_: "oasis.sis.state".into(), availability: Some(true), connectivity: Some(100) },
        access: SimHub { type_: "oasis.sis.hub".into(), visibility: HubVisibility::Private },
        directory: false,
        zones: vec![SimZone {
            type_: ZoneType::Physical,
            id: "zone-beta".into(),
            name: "Zone Beta".into(),
            state: Some(ZoneState {
                type_: "oasis.sis.zone.state".into(),
                mobility: Some(ZoneMobility::Static),
                geo: None, valid_from: None, valid_until: None,
            }),
        }],
        entities: vec![
            individual("entity-bob", "Bob"),
            agent_entity("entity-alertagent-2", "AlertAgent@SIS2"),
        ],
        devices: vec![],
    }
}

fn federation() -> SimCluster {
    SimCluster {
        type_: "oasis.federation".into(),
        id: "fed-oasis".into(),
        name: "OASIS Federation (SIS 1 + SIS 2)".into(),
        participants: vec![
            TypedRef::sis("sis-1"),
            TypedRef::sis("sis-2"),
        ],
    }
}

fn federated_events() -> Vec<SimEvent> {
    vec![
        SimEvent {
            id: "evt-001".into(),
            time: "PT0S".into(),
            kind: SimEventKind::Annotation(AnnotationPayload {
                text: "Federation active: SIS 1 + SIS 2.".into(),
                source: None, target: None, duration: Some("PT2S".into()),
            }),
        },
        // Zone Alert originates on SIS 1.
        SimEvent {
            id: "evt-002".into(),
            time: "PT2S".into(),
            kind: SimEventKind::AlertZone(AlertZonePayload {
                id: "alert-fed-001".into(),
                propagation: AlertPropagation::Zone,
                node: TypedRef::sis("sis-1"),
                zone: TypedRef::zone_physical("zone-alpha"),
                level: AlertLevel::Test,
                status: AlertStatus::Reported,
                name: "Test Alert — Zone Alpha".into(),
                description: Some("Origin event for federated escalation.".into()),
            }),
        },
        SimEvent {
            id: "evt-003".into(),
            time: "PT4S".into(),
            kind: SimEventKind::CdmPoll(CdmPollPayload {
                id: "cdm-poll-001".into(),
                node: TypedRef::sis("sis-1"),
                decision: "Escalate alert-fed-001 to Federated Alert?".into(),
                subject: Some(TypedRef::alert("alert-fed-001")),
                quorum: Some(CdmQuorum {
                    minimum: Some(1),
                    threshold: Some(0.5),
                    timeout: Some("PT10S".into()),
                }),
                entities: vec![
                    TypedRef::entity("entity-alertagent-1"),
                    TypedRef::entity("entity-alertagent-2"),
                ],
            }),
        },
        SimEvent {
            id: "evt-004".into(),
            time: "PT5S".into(),
            kind: SimEventKind::CdmVoteEvent(CdmVotePayload {
                poll: TypedRef::cdm_poll("cdm-poll-001"),
                entity: TypedRef::entity("entity-alertagent-1"),
                vote: CdmVote::Yes,
            }),
        },
        SimEvent {
            id: "evt-005".into(),
            time: "PT6S".into(),
            kind: SimEventKind::CdmVoteEvent(CdmVotePayload {
                poll: TypedRef::cdm_poll("cdm-poll-001"),
                entity: TypedRef::entity("entity-alertagent-2"),
                vote: CdmVote::Yes,
            }),
        },
        SimEvent {
            id: "evt-006".into(),
            time: "PT7S".into(),
            kind: SimEventKind::CdmResult(CdmResultPayload {
                poll: TypedRef::cdm_poll("cdm-poll-001"),
                outcome: CdmOutcome::Approved,
            }),
        },
        // Escalate to Federated Alert.
        SimEvent {
            id: "evt-007".into(),
            time: "PT8S".into(),
            kind: SimEventKind::AlertUpdate(AlertUpdatePayload {
                alert: TypedRef::alert("alert-fed-001"),
                propagation: Some(PropagationTransition {
                    source: TypedRef::zone_physical("zone-alpha"),
                    target: TypedRef::federation("fed-oasis"),
                }),
                level: None,
                status: Some(AlertStatus::Responding),
            }),
        },
        SimEvent {
            id: "evt-008".into(),
            time: "PT8S".into(),
            kind: SimEventKind::AlertFederated(AlertFederatedPayload {
                id: "alert-fed-001-escalated".into(),
                propagation: AlertPropagation::Federated,
                node: TypedRef::sis("sis-1"),
                cluster: TypedRef::federation("fed-oasis"),
                level: AlertLevel::Test,
                status: AlertStatus::Reported,
                name: "Federated Alert — OASIS Federation".into(),
                description: Some("Escalated from Zone Alpha on SIS 1.".into()),
            }),
        },
        // Propagation to SIS 2.
        SimEvent {
            id: "evt-009".into(),
            time: "PT9S".into(),
            kind: SimEventKind::Message(MessagePayload {
                source: TypedRef::sis("sis-1"),
                target: TypedRef::sis("sis-2"),
                label: Some("alert.federated".into()),
            }),
        },
        SimEvent {
            id: "evt-010".into(),
            time: "PT12S".into(),
            kind: SimEventKind::AlertUpdate(AlertUpdatePayload {
                alert: TypedRef::alert("alert-fed-001"),
                propagation: None,
                level: None,
                status: Some(AlertStatus::Resolved),
            }),
        },
        SimEvent {
            id: "evt-011".into(),
            time: "PT12S".into(),
            kind: SimEventKind::Annotation(AnnotationPayload {
                text: "Federated Alert resolved across the federation.".into(),
                source: None, target: None, duration: None,
            }),
        },
    ]
}

fn individual(id: &str, name: &str) -> SimEntity {
    SimEntity {
        type_: "oasis.entity".into(),
        id: id.into(),
        name: name.into(),
        role: EntityRole::Individual,
        capabilities: vec!["alert.acknowledge".into(), "alert.respond".into(), "cdm.vote".into()],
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
