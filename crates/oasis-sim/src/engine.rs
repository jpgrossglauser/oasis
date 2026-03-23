//! Simulation engine — loads a SimulationFile and replays events in time order
//! against live SIS instances.
//!
//! Time resolution:
//!   - ISO 8601 UTC absolute timestamps → converted to simulation-relative offsets
//!   - ISO 8601 durations (PT30S, PT2M, PT1M30S) → parsed to Duration
//!   - Legacy "t+<N>s" / "t+<N>m" offsets → also supported per spec

use crate::{
    cli::SimArgs,
    display::Display,
    scenarios,
};
use anyhow::{bail, Context, Result};
use chrono::{DateTime, Duration, Utc};
use oasis_matrix::{
    events::{
        format_alert_update, format_annotation, format_cdm_poll,
        format_cdm_result, format_cdm_vote, format_federated_alert,
        format_membership, format_open_alert, format_system_alert,
    },
    MatrixClient,
};
use oasis_types::sim::{
    AlertFederatedPayload, AlertOpenPayload, AlertSystemPayload, AlertUpdatePayload,
    AlertZonePayload, AnnotationPayload, CdmPollPayload, CdmResultPayload, CdmVotePayload,
    MembershipPayload, MessagePayload, SimEvent,
    SimEventKind, SimulationFile,
};
use std::{collections::HashMap, path::PathBuf, time::Duration as StdDuration};
use tracing::{debug, info, warn};

// ─── SIS registry ─────────────────────────────────────────────────────────────

/// Authenticated clients, one per SIS node ID present in the scenario.
struct SisRegistry {
    clients: HashMap<String, MatrixClient>,
    /// node_id → SIS base URL, for creating independent provisioning clients.
    urls: HashMap<String, String>,
    /// node_id → room_id mapping, built during setup.
    zone_rooms: HashMap<String, String>,
}

impl SisRegistry {
    fn client(&self, node_id: &str) -> Option<&MatrixClient> {
        self.clients.get(node_id)
    }
    fn record_zone(&mut self, zone_id: &str, room_id: &str) {
        self.zone_rooms.insert(zone_id.to_owned(), room_id.to_owned());
    }
    fn room_for_zone(&self, zone_id: &str) -> Option<&str> {
        self.zone_rooms.get(zone_id).map(String::as_str)
    }
}

// ─── Entry point ──────────────────────────────────────────────────────────────

pub async fn run(args: SimArgs) -> Result<()> {
    let sim_file = load_scenario(&args).await?;

    if args.validate {
        validate(&sim_file)?;
        Display::ok_static("Scenario is valid.");
        return Ok(());
    }

    validate(&sim_file)?;

    let display = Display::new(&sim_file.meta.name);
    display.header();

    // Map node IDs to SIS URLs by index order: first node → sis1, etc.
    let sis_urls: Vec<&str> = vec![&args.sis1, &args.sis2, &args.sis3];

    // Initialise the registry — empty until populated below.
    let mut registry = SisRegistry {
        clients: HashMap::new(),
        urls: HashMap::new(),
        zone_rooms: HashMap::new(),
    };

    // Single login per SIS — the same session is used for both provisioning
    // and event replay. Creating two sessions for the same user on the same
    // SIS causes Synapse to invalidate the earlier one.
    display.section("Authenticating");
    for (idx, node) in sim_file.nodes.iter().enumerate() {
        let url = sis_urls.get(idx).copied().unwrap_or(&args.sis1);
        registry.urls.insert(node.id.clone(), url.to_owned());
        display.step(&format!("Authenticating on {} ({})…", node.name, url));
        let client = MatrixClient::new(url).context("building Matrix client")?;
        client
            .login(&args.admin_username, &args.admin_password)
            .await
            .with_context(|| format!("login on {url}"))?;
        registry.clients.insert(node.id.clone(), client);
        display.ok(&format!("Authenticated on {}", node.name));
    }

    // Provision topology using the already-authenticated registry clients.
    display.section("Provisioning topology");
    provision(&sim_file, &mut registry, &args).await?;


    // Log provisioned zone→room mappings for visibility.
    if registry.zone_rooms.is_empty() {
        display.warn("No zones were provisioned. Alert events will fail.");
    } else {
        for (zone_id, room_id) in &registry.zone_rooms {
            display.step(&format!("Zone '{zone_id}' → {room_id}"));
        }
    }

    // Sort events by simulation time.
    let mut events = sim_file.events.clone();
    sort_events_by_time(&mut events)?;

    let base_time = resolve_base_time(&events);

    // Replay events.
    display.section("Replaying events");
    let total = events.len();
    for (i, event) in events.iter().enumerate() {
        let offset = event_offset(event, base_time)?;
        if args.speed > 0.0 {
            let delay_ms = (offset.num_milliseconds() as f64 / args.speed).max(0.0) as u64;
            if i > 0 && delay_ms > 0 {
                tokio::time::sleep(StdDuration::from_millis(delay_ms)).await;
            }
        }
        display.event(i + 1, total, &event.id, event_type_label(&event.kind));
        if let Err(e) = replay_event(event, &registry).await {
            display.warn(&format!("Event {} failed: {e:#}", event.id));
        }
    }

    display.done();
    Ok(())
}

// ─── Scenario loading ─────────────────────────────────────────────────────────

async fn load_scenario(args: &SimArgs) -> Result<SimulationFile> {
    if let Some(path) = &args.file {
        load_from_file(path)
    } else if let Some(name) = &args.scenario {
        load_builtin(name)
    } else {
        bail!("Specify --file <path> or --scenario <name>.\nBuilt-in scenarios: zone, system, federated, open");
    }
}

fn load_from_file(path: &PathBuf) -> Result<SimulationFile> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("reading scenario file {:?}", path))?;
    serde_json::from_str(&content)
        .with_context(|| format!("parsing scenario file {:?}", path))
}

fn load_builtin(name: &str) -> Result<SimulationFile> {
    match name {
        "zone" => Ok(scenarios::zone_alert()),
        "system" => Ok(scenarios::system_alert()),
        "federated" => Ok(scenarios::federated_alert()),
        "open" => Ok(scenarios::open_alert()),
        other => bail!(
            "Unknown built-in scenario '{}'. Available: zone, system, federated, open",
            other
        ),
    }
}

// ─── Validation ───────────────────────────────────────────────────────────────

fn validate(sim: &SimulationFile) -> Result<()> {
    // IDs must be globally unique.
    let mut seen = std::collections::HashSet::new();
    for node in &sim.nodes {
        if !seen.insert(node.id.clone()) {
            bail!("Duplicate ID: {}", node.id);
        }
        for zone in &node.zones {
            if !seen.insert(zone.id.clone()) {
                bail!("Duplicate ID: {}", zone.id);
            }
        }
        for entity in &node.entities {
            if !seen.insert(entity.id.clone()) {
                bail!("Duplicate ID: {}", entity.id);
            }
        }
        for device in &node.devices {
            if !seen.insert(device.id.clone()) {
                bail!("Duplicate ID: {}", device.id);
            }
        }
    }
    for cluster in &sim.clusters {
        if !seen.insert(cluster.id.clone()) {
            bail!("Duplicate ID: {}", cluster.id);
        }
    }
    for event in &sim.events {
        if !seen.insert(event.id.clone()) {
            bail!("Duplicate event ID: {}", event.id);
        }
    }
    if sim.nodes.is_empty() {
        bail!("Scenario must contain at least one SIS node.");
    }
    if sim.events.is_empty() {
        bail!("Scenario must contain at least one event.");
    }
    Ok(())
}

// ─── Topology provisioning ────────────────────────────────────────────────────

/// Retry an async Matrix operation on 429, respecting the retry_after_ms hint.
macro_rules! retry_on_429 {
    ($op:expr) => {{
        let max = 8u32;
        let mut attempt = 0u32;
        loop {
            match $op.await {
                Ok(v) => break Ok(v),
                Err(oasis_matrix::MatrixError::Api { status: 429, ref body }) => {
                    attempt += 1;
                    if attempt >= max {
                        break Err(oasis_matrix::MatrixError::Api {
                            status: 429,
                            body: body.clone(),
                        });
                    }
                    let wait_ms = serde_json::from_str::<serde_json::Value>(body)
                        .ok()
                        .and_then(|v| v["retry_after_ms"].as_u64())
                        .unwrap_or(2000)
                        + 200;
                    warn!("Rate limited (attempt {}/{}), waiting {}ms…", attempt, max, wait_ms);
                    tokio::time::sleep(std::time::Duration::from_millis(wait_ms)).await;
                }
                Err(e) => break Err(e),
            }
        }
    }};
}

/// Invite a user to a room, retrying automatically on 429 rate-limit responses.
/// Respects the `retry_after_ms` hint from Synapse when present.
async fn invite_with_retry(
    client: &MatrixClient,
    room_id: &str,
    user_id: &str,
) -> Result<(), oasis_matrix::MatrixError> {
    let max_attempts = 8;
    let mut attempt = 0;
    loop {
        match client.invite_user(room_id, user_id).await {
            Ok(()) => return Ok(()),
            Err(oasis_matrix::MatrixError::Api { status: 429, ref body }) => {
                attempt += 1;
                if attempt >= max_attempts {
                    return Err(oasis_matrix::MatrixError::Api {
                        status: 429,
                        body: body.clone(),
                    });
                }
                // Parse retry_after_ms from Synapse response, fall back to 2s.
                let wait_ms = serde_json::from_str::<serde_json::Value>(body)
                    .ok()
                    .and_then(|v| v["retry_after_ms"].as_u64())
                    .unwrap_or(2000)
                    // Add a small buffer on top of what Synapse asks for.
                    + 200;
                warn!(
                    "Rate limited inviting {} (attempt {}/{}), waiting {}ms",
                    user_id, attempt, max_attempts, wait_ms
                );
                tokio::time::sleep(std::time::Duration::from_millis(wait_ms)).await;
            }
            Err(e) => return Err(e),
        }
    }
}

/// Check that all registry tokens are still valid. Returns the ID of the
/// first node whose token has been invalidated, if any.
async fn check_all_tokens(registry: &SisRegistry) -> Option<String> {
    for (node_id, client) in &registry.clients {
        if client.get::<serde_json::Value>(
            "/_matrix/client/v3/account/whoami"
        ).await.is_err() {
            return Some(node_id.clone());
        }
    }
    None
}

async fn provision(
    sim: &SimulationFile,
    registry: &mut SisRegistry,
    args: &SimArgs,
) -> Result<()> {
    for node in &sim.nodes {
        // Verify ALL registry tokens are still valid before provisioning this node.
        for (check_id, check_client) in &registry.clients {
            match check_client.get::<serde_json::Value>(
                "/_matrix/client/v3/account/whoami"
            ).await {
                Ok(_) => debug!("Token OK for {check_id}"),
                Err(e) => anyhow::bail!(
                    "Token for node '{check_id}' was invalidated before provisioning \
                     node '{}'. Last operation may have caused the invalidation. \
                     Error: {e}", node.id
                ),
            }
        }

        // Reuse the already-authenticated registry client — no second login.
        let client = registry.clients.get(&node.id)
            .with_context(|| format!(
                "No authenticated client for node '{}'. Authentication must succeed \
                 before provisioning can run.", node.id
            ))?
            .clone();
        let sis_url = registry.urls.get(&node.id).cloned().unwrap_or_default();

        // Derive home_server from the SIS URL — authoritative and always correct.
        // e.g. "http://sis2.oasis.local:8080" → "sis2.oasis.local"
        let url_stripped = sis_url
            .strip_prefix("https://")
            .or_else(|| sis_url.strip_prefix("http://"))
            .unwrap_or(&sis_url);
        let home_server = url_stripped
            .split('/').next().unwrap_or(url_stripped)
            .split(':').next().unwrap_or(url_stripped)  // strip port
            .to_owned();
        for entity in &node.entities {
            // entity.id is a slug (e.g. "entity-alice"). Register with that
            // local part — Synapse creates @entity-alice:<homeserver>.
            let local_part = entity.id
                .split(':').next().unwrap_or(&entity.id)
                .trim_start_matches('@');
            debug!("Registering entity @{}:{}", local_part, home_server);
            match retry_on_429!(client.register_user(local_part, &args.default_password)) {
                Ok(_) => {
                    debug!("Registered entity @{}:{}", local_part, home_server);
                    // Exempt the entity from Synapse rate limiting.
                    let matrix_id = format!("@{}:{}", local_part, home_server);
                    let _ = client.override_ratelimit(&matrix_id).await;
                }
                Err(oasis_matrix::MatrixError::Api { status: 400, .. }) => {
                    // M_USER_IN_USE — entity already exists, that's fine.
                    debug!("Entity @{}:{} already exists", local_part, home_server);
                }
                Err(e) => anyhow::bail!(
                    "Failed to register entity @{}:{}: {e}", local_part, home_server
                ),
            }
            if let Some(dead) = check_all_tokens(registry).await {
                anyhow::bail!(
                    "Token for '{dead}' was invalidated after registering \
                     entity @{local_part}:{home_server}"
                );
            }
        }

        // Create zones.
        for zone in &node.zones {
            debug!("Creating zone {} on {}", zone.id, node.id);
            use oasis_matrix::rooms::{JoinRule, RoomVisibility};
            let room_id = match client
                .create_room(&zone.name, RoomVisibility::Private, JoinRule::Invite)
                .await
            {
                Ok(id) => id,
                Err(e) => anyhow::bail!(
                    "Failed to create zone '{}' on node '{}': {e}", zone.id, node.id
                ),
            };
            let admin_id = client.user_id()
                .context("Admin user_id missing after login")?;
            client.set_power_levels(&room_id, &admin_id).await
                .with_context(|| format!("Failed to set power levels on room {room_id}"))?;
            registry.record_zone(&zone.id, &room_id);
            info!("Zone '{}' provisioned as room {}", zone.id, room_id);
            if let Some(dead) = check_all_tokens(registry).await {
                anyhow::bail!(
                    "Token for '{dead}' was invalidated after creating zone '{}'",
                    zone.id
                );
            }

            // Invite each entity then join as them using their own credentials
            // (a fresh independent client per entity — no impersonation, no
            // admin session side-effects).
            for entity in &node.entities {
                let local_part = entity.id
                    .split(':').next().unwrap_or(&entity.id)
                    .trim_start_matches('@');
                let matrix_id = format!("@{}:{}", local_part, home_server);
                // Invite with automatic retry on 429 (rate limit).
                invite_with_retry(&client, &room_id, &matrix_id).await
                    .with_context(|| format!(
                        "Failed to invite {matrix_id} to room {room_id}"
                    ))?;
                if let Some(dead) = check_all_tokens(registry).await {
                    anyhow::bail!(
                        "Token for '{dead}' was invalidated after inviting \
                         {matrix_id} to room {room_id}"
                    );
                }
                // Join as the entity using its own credentials.
                let entity_client = MatrixClient::new(&sis_url)
                    .context("building entity client")?;
                match retry_on_429!(entity_client.login(local_part, &args.default_password)) {
                    Ok(_) => {
                        entity_client.join_room(&room_id).await
                            .with_context(|| format!(
                                "Entity {matrix_id} could not join room {room_id}"
                            ))?;
                        debug!("Entity {} joined {}", matrix_id, room_id);
                    }
                    Err(e) => anyhow::bail!(
                        "Failed to log in as entity {matrix_id}: {e}"
                    ),
                }
                if let Some(dead) = check_all_tokens(registry).await {
                    anyhow::bail!(
                        "Token for '{dead}' was invalidated after entity \
                         {matrix_id} logged in and joined {room_id}"
                    );
                }
            }
        }
    }
    Ok(())
}

// ─── Event replay ─────────────────────────────────────────────────────────────

async fn replay_event(event: &SimEvent, registry: &SisRegistry) -> Result<()> {
    match &event.kind {
        SimEventKind::AlertZone(p) => replay_alert_zone(p, registry).await,
        SimEventKind::AlertSystem(p) => replay_alert_system(p, registry).await,
        SimEventKind::AlertFederated(p) => replay_alert_federated(p, registry).await,
        SimEventKind::AlertOpen(p) => replay_alert_open(p, registry).await,
        SimEventKind::AlertUpdate(p) => replay_alert_update(p, registry).await,
        SimEventKind::Message(p) => replay_message(p, registry).await,
        SimEventKind::CdmPoll(p) => replay_cdm_poll(p, registry).await,
        SimEventKind::CdmVoteEvent(p) => replay_cdm_vote(p, registry).await,
        SimEventKind::CdmResult(p) => replay_cdm_result(p, registry).await,
        SimEventKind::MembershipJoin(p) => replay_membership(p, "join", registry).await,
        SimEventKind::MembershipLeave(p) => replay_membership(p, "leave", registry).await,
        SimEventKind::SisState(_) |
        SimEventKind::ZoneState(_) |
        SimEventKind::EntityState(_) |
        SimEventKind::DeviceState(_) => {
            // State events update the simulation model — no live Matrix action needed.
            debug!("State event {} — model update only", event.id);
            Ok(())
        }
        SimEventKind::Annotation(p) => {
            let text = format_annotation(&p.text);
            post_annotation_to_all(&text, registry).await;
            replay_annotation(p)
        }
        SimEventKind::Unknown => {
            warn!("Unknown event type in {} — skipping per extensibility rules", event.id);
            Ok(())
        }
    }
}

async fn replay_alert_zone(p: &AlertZonePayload, registry: &SisRegistry) -> Result<()> {
    let client = require_client(registry, &p.node.id)?;
    // Resolve zone ID → Matrix room ID.
    let room_id = registry
        .room_for_zone(&p.zone.id)
        .map(str::to_owned)
        .with_context(|| format!(
            "Zone '{}' was not provisioned — no Matrix room ID found. \
             Check that the zone ID in the scenario matches a zone declared \
             in the nodes array.",
            p.zone.id
        ))?;
    let event = oasis_matrix::events::AlertEvent {
        alert_id: p.id.clone(),
        name: p.name.clone(),
        description: p.description.clone(),
        level: p.level.clone(),
        status: p.status.clone(),
        propagation: p.propagation.clone(),
        zone_id: Some(p.zone.id.clone()),
    };
    client.send_alert(&room_id, event).await
        .with_context(|| format!(
            "Failed to send alert '{}' to room '{}'",
            p.id, room_id
        ))?;
    Ok(())
}

/// Post a plain text message to every zone room belonging to `node_id`.
async fn post_to_all_zones(node_id: &str, text: &str, registry: &SisRegistry) {
    let client = match registry.client(node_id) {
        Some(c) => c,
        None => return,
    };
    for (_zone_id, room_id) in &registry.zone_rooms {
        let _ = client.post_text(room_id, text).await;
    }
}

async fn replay_alert_system(p: &AlertSystemPayload, registry: &SisRegistry) -> Result<()> {
    let text = format_system_alert(
        &p.name,
        &p.description,
        &p.level.to_string().to_uppercase(),
        &p.status.to_string(),
    );
    post_to_all_zones(&p.node.id, &text, registry).await;
    info!("System alert {} dispatched (level={})", p.id, p.level);
    Ok(())
}

async fn replay_alert_federated(p: &AlertFederatedPayload, registry: &SisRegistry) -> Result<()> {
    let text = format_federated_alert(
        &p.name,
        &p.description,
        &p.level.to_string().to_uppercase(),
        &p.status.to_string(),
        &p.cluster.id,
    );
    post_to_all_zones(&p.node.id, &text, registry).await;
    info!("Federated alert {} → cluster {} (level={})", p.id, p.cluster.id, p.level);
    Ok(())
}

async fn replay_alert_open(p: &AlertOpenPayload, registry: &SisRegistry) -> Result<()> {
    let text = format_open_alert(
        &p.name,
        &p.description,
        &p.level.to_string().to_uppercase(),
        &p.status.to_string(),
    );
    // Propagate to all known nodes per spec §Open Alert/Propagation.
    for (node_id, _) in &registry.clients {
        post_to_all_zones(node_id, &text, registry).await;
    }
    info!("Open alert {} originating from {} (level={})", p.id, p.node.id, p.level);
    Ok(())
}

async fn replay_alert_update(p: &AlertUpdatePayload, registry: &SisRegistry) -> Result<()> {
    let text = format_alert_update(
        &p.alert.id,
        p.status.as_ref().map(|s| s.to_string()).as_deref(),
        p.level.as_ref().map(|l| l.to_string().to_uppercase()).as_deref(),
    );
    // Post to all zones — we don't know which zone the alert lives in at update time.
    for (node_id, _) in &registry.clients {
        post_to_all_zones(node_id, &text, registry).await;
    }
    info!("Alert update -> {}", p.alert.id);
    Ok(())
}

async fn replay_message(p: &MessagePayload, _registry: &SisRegistry) -> Result<()> {
    debug!(
        "Message flow: {} → {} (label={:?})",
        p.source.id, p.target.id, p.label
    );
    Ok(())
}

async fn replay_cdm_poll(p: &CdmPollPayload, registry: &SisRegistry) -> Result<()> {
    let text = format_cdm_poll(&p.decision, &p.id);
    post_to_all_zones(&p.node.id, &text, registry).await;
    info!("CDM poll {} started on {}: {}", p.id, p.node.id, p.decision);
    Ok(())
}

async fn replay_cdm_vote(p: &CdmVotePayload, registry: &SisRegistry) -> Result<()> {
    let text = format_cdm_vote(&p.entity.id, &format!("{:?}", p.vote), &p.poll.id);
    // Vote comes from an entity — post to the node that hosts the poll.
    // We use all zones as a fallback since we don't track poll→node→zone mapping.
    for (node_id, _) in &registry.clients {
        post_to_all_zones(node_id, &text, registry).await;
    }
    info!("CDM vote by {} on poll {}", p.entity.id, p.poll.id);
    Ok(())
}

async fn replay_cdm_result(p: &CdmResultPayload, registry: &SisRegistry) -> Result<()> {
    let text = format_cdm_result(&format!("{:?}", p.outcome), &p.poll.id);
    for (node_id, _) in &registry.clients {
        post_to_all_zones(node_id, &text, registry).await;
    }
    info!("CDM result for poll {}: {:?}", p.poll.id, p.outcome);
    Ok(())
}

async fn replay_membership(p: &MembershipPayload, action: &str, registry: &SisRegistry) -> Result<()> {
    let text = format_membership(action, &p.source.id, &p.target.id);
    for (node_id, _) in &registry.clients {
        post_to_all_zones(node_id, &text, registry).await;
    }
    info!("Membership {}: {} -> {}", action, p.source.id, p.target.id);
    Ok(())
}

fn replay_annotation(p: &AnnotationPayload) -> Result<()> {
    Display::annotation(&p.text);
    Ok(())
}

/// Post annotation text to all zones across all nodes.
async fn post_annotation_to_all(text: &str, registry: &SisRegistry) {
    for (node_id, _) in &registry.clients {
        post_to_all_zones(node_id, text, registry).await;
    }
}

// ─── Time utilities ───────────────────────────────────────────────────────────

/// Sort events by their simulation time offset.
fn sort_events_by_time(events: &mut Vec<SimEvent>) -> Result<()> {
    // Parse all times to milliseconds for comparison.
    events.sort_by_key(|e| parse_time_ms(&e.time).unwrap_or(0));
    Ok(())
}

/// Resolve a base absolute timestamp from the events array.
/// If the first event carries an absolute ISO 8601 time, that becomes T=0.
/// If all events use duration offsets, base is now.
fn resolve_base_time(events: &[SimEvent]) -> Option<DateTime<Utc>> {
    for e in events {
        if let Ok(dt) = e.time.parse::<DateTime<Utc>>() {
            return Some(dt);
        }
    }
    None
}

/// Compute the Duration offset for an event relative to base_time.
fn event_offset(event: &SimEvent, base_time: Option<DateTime<Utc>>) -> Result<Duration> {
    let t = &event.time;

    // Try absolute ISO 8601.
    if let Ok(dt) = t.parse::<DateTime<Utc>>() {
        if let Some(base) = base_time {
            return Ok(dt - base);
        }
        return Ok(Duration::zero());
    }

    // Try ISO 8601 duration (PTnS, PTnM, PTnMnS).
    if t.starts_with("PT") || t.starts_with("P") {
        return parse_iso_duration(t);
    }

    // Try legacy "t+<N>s" / "t+<N>m".
    if let Some(rest) = t.strip_prefix("t+") {
        if let Some(s) = rest.strip_suffix('s') {
            let secs: i64 = s.parse().context("parsing t+Ns offset")?;
            return Ok(Duration::seconds(secs));
        }
        if let Some(m) = rest.strip_suffix('m') {
            let mins: i64 = m.parse().context("parsing t+Nm offset")?;
            return Ok(Duration::minutes(mins));
        }
    }

    bail!("Cannot parse event time: {}", t)
}

/// Parse an ISO 8601 duration string into a chrono::Duration.
/// Supports: PT0S, PT30S, PT2M, PT1M30S, PT0.030S
fn parse_iso_duration(s: &str) -> Result<Duration> {
    // Strip leading "PT" (we only handle time components, not date).
    let s = s.strip_prefix("PT").unwrap_or(s.strip_prefix("P").unwrap_or(s));

    let mut total_ms: i64 = 0;
    let mut buf = String::new();

    for ch in s.chars() {
        match ch {
            '0'..='9' | '.' => buf.push(ch),
            'H' => {
                let h: f64 = buf.parse().context("parsing H in duration")?;
                total_ms += (h * 3_600_000.0) as i64;
                buf.clear();
            }
            'M' => {
                let m: f64 = buf.parse().context("parsing M in duration")?;
                total_ms += (m * 60_000.0) as i64;
                buf.clear();
            }
            'S' => {
                let sec: f64 = buf.parse().context("parsing S in duration")?;
                total_ms += (sec * 1_000.0) as i64;
                buf.clear();
            }
            _ => {}
        }
    }
    Ok(Duration::milliseconds(total_ms))
}

/// Parse a time string to milliseconds (for sort ordering only).
fn parse_time_ms(t: &str) -> Result<i64> {
    if let Ok(dt) = t.parse::<DateTime<Utc>>() {
        return Ok(dt.timestamp_millis());
    }
    parse_iso_duration(t).map(|d| d.num_milliseconds()).or_else(|_| {
        if let Some(rest) = t.strip_prefix("t+") {
            if let Some(s) = rest.strip_suffix('s') {
                return Ok(s.parse::<i64>().unwrap_or(0) * 1000);
            }
            if let Some(m) = rest.strip_suffix('m') {
                return Ok(m.parse::<i64>().unwrap_or(0) * 60_000);
            }
        }
        Ok(0)
    })
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn require_client<'a>(registry: &'a SisRegistry, node_id: &str) -> Result<&'a MatrixClient> {
    registry
        .client(node_id)
        .with_context(|| format!("no authenticated client for node '{node_id}'"))
}

fn event_type_label(kind: &SimEventKind) -> &'static str {
    match kind {
        SimEventKind::AlertZone(_) => "alert.zone",
        SimEventKind::AlertSystem(_) => "alert.system",
        SimEventKind::AlertFederated(_) => "alert.federated",
        SimEventKind::AlertOpen(_) => "alert.open",
        SimEventKind::AlertUpdate(_) => "alert.update",
        SimEventKind::SisState(_) => "sis.state",
        SimEventKind::ZoneState(_) => "zone.state",
        SimEventKind::EntityState(_) => "entity.state",
        SimEventKind::DeviceState(_) => "device.state",
        SimEventKind::Message(_) => "message",
        SimEventKind::CdmPoll(_) => "cdm.poll",
        SimEventKind::CdmVoteEvent(_) => "cdm.vote",
        SimEventKind::CdmResult(_) => "cdm.result",
        SimEventKind::MembershipJoin(_) => "membership.join",
        SimEventKind::MembershipLeave(_) => "membership.leave",
        SimEventKind::Annotation(_) => "annotation",
        SimEventKind::Unknown => "unknown",
    }
}
