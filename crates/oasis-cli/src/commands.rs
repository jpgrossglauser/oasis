//! Command implementations and dispatch.

use crate::{
    cli::{
        Cli, Command, ConfigSubCommand, DeviceCommand, DeviceMetadataCommand,
        EntityCommand, EntityMetadataCommand, ZoneCommand, ZoneMetadataCommand,
    },
    config::Session,
    output,
};
use anyhow::{bail, Context, Result};
use oasis_matrix::{
    rooms::{JoinRule, RoomVisibility},
    MatrixClient,
};
use oasis_types::alert::{AlertLevel, AlertPropagation, AlertStatus};
use serde_json::json;
use uuid::Uuid;

/// Top-level dispatch — route CLI commands to their implementations.
pub async fn dispatch(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Login(args) => cmd_login(&args.url, &args.username, &args.password).await,
        Command::Logout => cmd_logout().await,
        Command::Config(args) => match args.sub {
            ConfigSubCommand::Show => cmd_config_show(),
        },
        Command::Zone(sub) => dispatch_zone(sub).await,
        Command::Entity(sub) => dispatch_entity(sub).await,
        Command::Device(sub) => dispatch_device(sub).await,
        Command::Alert(args) => {
            cmd_alert_send(
                args.zone.as_deref(),
                &args.level,
                &args.propagation,
                &args.name,
                args.description.as_deref(),
                args.cluster.as_deref(),
            )
            .await
        }
        Command::Version => {
            println!("oasis-cli {}", env!("CARGO_PKG_VERSION"));
            println!("DEMP-SPEC profile: 0.6.0");
            Ok(())
        }
        Command::Monitor(args) => cmd_monitor(args).await,
    }
}

// ─── Auth ─────────────────────────────────────────────────────────────────────

async fn cmd_login(url: &str, username: &str, password: &str) -> Result<()> {
    output::info(&format!("Connecting to {url}…"));
    let client = MatrixClient::new(url)?;
    let resp = client
        .login(username, password)
        .await
        .context("login failed")?;

    let session = Session {
        sis_url: url.to_owned(),
        access_token: resp.access_token,
        user_id: resp.user_id.clone(),
        home_server: resp.home_server.clone(),
        device_id: resp.device_id,
    };
    session.save().context("saving session")?;

    output::ok(&format!("Authenticated as {} on {}", resp.user_id, resp.home_server));
    Ok(())
}

async fn cmd_logout() -> Result<()> {
    let session = Session::load()?;
    let client = authed_client(&session)?;
    client.logout().await.context("server logout failed")?;
    Session::delete().context("removing session file")?;
    output::ok("Logged out");
    Ok(())
}

fn cmd_config_show() -> Result<()> {
    let session = Session::load()?;
    let v = json!({
        "sis_url":     session.sis_url,
        "user_id":     session.user_id,
        "home_server": session.home_server,
        "device_id":   session.device_id,
    });
    output::json(&v);
    Ok(())
}

// ─── Zone ─────────────────────────────────────────────────────────────────────

async fn dispatch_zone(sub: ZoneCommand) -> Result<()> {
    match sub {
        ZoneCommand::Create(args) => {
            let vis = parse_visibility(&args.visibility)?;
            let join = parse_join_rule(&args.access)?;
            cmd_zone_create(&args.name, vis, join).await
        }
        ZoneCommand::Delete(args) => cmd_zone_delete(&args.id).await,
        ZoneCommand::Metadata(meta) => dispatch_zone_metadata(meta).await,
    }
}

async fn cmd_zone_create(name: &str, visibility: RoomVisibility, join: JoinRule) -> Result<()> {
    let session = Session::load()?;
    let client = authed_client(&session)?;

    let room_id = client
        .create_room(name, visibility, join)
        .await
        .context("creating zone")?;

    let admin_id = &session.user_id;
    client
        .set_power_levels(&room_id, admin_id)
        .await
        .context("setting power levels")?;

    output::ok(&format!("Zone created: {room_id}"));
    output::json(&json!({ "id": room_id }));
    Ok(())
}

async fn cmd_zone_delete(zone_id: &str) -> Result<()> {
    let session = Session::load()?;
    let client = authed_client(&session)?;
    client.delete_room(zone_id).await.context("deleting zone")?;
    output::ok(&format!("Zone deleted: {zone_id}"));
    Ok(())
}

async fn dispatch_zone_metadata(sub: ZoneMetadataCommand) -> Result<()> {
    match sub {
        ZoneMetadataCommand::Set(args) => {
            let zone_type = match args.r#type.as_str() {
                "physical" => "oasis.sis.zone.physical",
                "virtual" => "oasis.sis.zone.virtual",
                other => bail!("unknown zone type '{}' — use physical or virtual", other),
            };

            let mobility = args.mobility.as_deref().map(|m| match m {
                "dynamic" => "dynamic",
                _ => "static",
            });

            // Build a simple GeoJSON Point if lat/lon provided.
            let geo = match (args.latitude, args.longitude) {
                (Some(lat), Some(lon)) => Some(json!({
                    "type": "Point",
                    "coordinates": [lon, lat]
                })),
                _ => None,
            };

            let metadata = json!({
                "TYPE": zone_type,
                "MOBILITY": mobility,
                "WIDTH":  args.width.map(|v| v.to_string()),
                "LENGTH": args.length.map(|v| v.to_string()),
                "VISIBILITY": args.visibility,
                "ACCES": args.access,
                "geo": geo,
            });

            let session = Session::load()?;
            let client = authed_client(&session)?;

            if let Some(vis_str) = &args.visibility {
                let vis = parse_visibility(vis_str)?;
                client.set_room_visibility(&args.id, vis).await.context("setting visibility")?;
            }
            if let Some(acc_str) = &args.access {
                let join = parse_join_rule(acc_str)?;
                client.set_join_rules(&args.id, join).await.context("setting join rule")?;
            }

            client
                .set_zone_metadata(&args.id, &metadata)
                .await
                .context("setting zone metadata")?;
            output::ok(&format!("Zone metadata updated: {}", args.id));
            Ok(())
        }
        ZoneMetadataCommand::Get(args) => {
            let session = Session::load()?;
            let client = authed_client(&session)?;
            let meta = client
                .get_zone_metadata(&args.id)
                .await
                .context("fetching zone metadata")?;
            output::json(&meta);
            Ok(())
        }
    }
}

// ─── Entity ───────────────────────────────────────────────────────────────────

async fn dispatch_entity(sub: EntityCommand) -> Result<()> {
    match sub {
        EntityCommand::Create(args) => cmd_entity_create(&args.username, &args.password).await,
        EntityCommand::Add(args) => {
            cmd_entity_add(&args.id, &args.zone, args.sis_url.as_deref()).await
        }
        EntityCommand::Metadata(meta) => dispatch_entity_metadata(meta).await,
    }
}

async fn cmd_entity_create(username: &str, password: &str) -> Result<()> {
    let session = Session::load()?;
    let client = authed_client(&session)?;
    let resp = client
        .register_user(username, password)
        .await
        .context("registering entity")?;
    output::ok(&format!("Entity created: {}", resp.user_id));
    Ok(())
}

async fn cmd_entity_add(entity_id: &str, zone_id: &str, remote_sis_url: Option<&str>) -> Result<()> {
    let session = Session::load()?;
    let client = authed_client(&session)?;

    let remote = match remote_sis_url {
        Some(url) => {
            // For federated join: log in as admin on the remote SIS so we can
            // impersonate the remote entity.
            // We use the same root credentials — in production these should be
            // stored per-SIS in a federation configuration.
            let rc = MatrixClient::new(url)?;
            output::info(&format!("Connecting to remote SIS: {url}"));
            Some(rc)
        }
        None => None,
    };

    client
        .add_entity_to_zone(entity_id, zone_id, remote.as_ref())
        .await
        .context("adding entity to zone")?;

    output::ok(&format!("{entity_id} joined {zone_id}"));
    Ok(())
}

async fn dispatch_entity_metadata(sub: EntityMetadataCommand) -> Result<()> {
    match sub {
        EntityMetadataCommand::Set(args) => {
            let role = match args.role.as_str() {
                "individual" => "oasis.entity.role.individual",
                "organization" => "oasis.entity.role.organization",
                "agent" => "oasis.entity.role.agent",
                other => bail!("unknown role '{}' — use individual, organization or agent", other),
            };
            let metadata = json!({ "ROLE": role });
            let session = Session::load()?;
            let client = authed_client(&session)?;
            client
                .set_entity_metadata(&args.id, &metadata)
                .await
                .context("setting entity metadata")?;
            output::ok(&format!("Entity metadata updated: {}", args.id));
            Ok(())
        }
        EntityMetadataCommand::Get(args) => {
            // Entity metadata is stored in Matrix account_data — just print it.
            let session = Session::load()?;
            let client = authed_client(&session)?;
            // Use a raw GET on the account_data path.
            let path = format!(
                "/_matrix/client/v3/user/{}/account_data/oasis.entity",
                url_encode(&args.id)
            );
            let meta: serde_json::Value = client.get(&path).await.context("fetching entity metadata")?;
            output::json(&meta);
            Ok(())
        }
    }
}

// ─── Device ───────────────────────────────────────────────────────────────────

async fn dispatch_device(sub: DeviceCommand) -> Result<()> {
    match sub {
        DeviceCommand::Metadata(meta) => dispatch_device_metadata(meta).await,
    }
}

async fn dispatch_device_metadata(sub: DeviceMetadataCommand) -> Result<()> {
    match sub {
        DeviceMetadataCommand::Set(args) => {
            let mode = match args.mode.as_str() {
                "active" => "active",
                "passive" => "passive",
                other => bail!("unknown device mode '{}' — use active or passive", other),
            };
            let metadata = json!({
                "MODE": mode,
                "OWNER": args.entity,
            });
            let session = Session::load()?;
            let client = authed_client(&session)?;
            client
                .set_device_metadata(&args.entity, &args.id, &metadata)
                .await
                .context("setting device metadata")?;
            output::ok(&format!("Device {} metadata updated", args.id));
            Ok(())
        }
        DeviceMetadataCommand::Get(args) => {
            let session = Session::load()?;
            let client = authed_client(&session)?;
            let path = format!(
                "/_matrix/client/v3/user/{}/account_data/oasis.device/{}",
                url_encode(&args.entity),
                args.id,
            );
            let meta: serde_json::Value = client.get(&path).await.context("fetching device metadata")?;
            output::json(&meta);
            Ok(())
        }
    }
}

// ─── Alert ────────────────────────────────────────────────────────────────────

async fn cmd_alert_send(
    zone_id: Option<&str>,
    level_str: &str,
    propagation_str: &str,
    name: &str,
    description: Option<&str>,
    cluster_id: Option<&str>,
) -> Result<()> {
    let level = parse_alert_level(level_str)?;
    let propagation = parse_alert_propagation(propagation_str)?;

    // Zone is required for zone-scoped alerts.
    if propagation == AlertPropagation::Zone && zone_id.is_none() {
        bail!("--zone is required for zone-scoped alerts");
    }
    if propagation == AlertPropagation::Federated && cluster_id.is_none() {
        bail!("--cluster is required for federated alerts");
    }

    let target_zone = zone_id.context("--zone required")?;

    let session = Session::load()?;
    let client = authed_client(&session)?;

    let alert_id = format!("alert-{}", Uuid::new_v4().simple());

    let event = oasis_matrix::events::AlertEvent {
        alert_id: alert_id.clone(),
        name: name.to_owned(),
        description: description.map(str::to_owned),
        level,
        status: AlertStatus::Reported,
        propagation,
        zone_id: zone_id.map(str::to_owned),
    };

    let event_id = client
        .send_alert(target_zone, event)
        .await
        .context("sending alert")?;

    output::ok(&format!("Alert sent — id={alert_id}, event={event_id}"));
    Ok(())
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn authed_client(session: &Session) -> Result<MatrixClient> {
    let client = MatrixClient::new(&session.sis_url)?;
    // Re-inject the stored token into the client's auth state.
    client.set_auth(
        session.access_token.clone(),
        session.user_id.clone(),
        session.home_server.clone(),
        session.device_id.clone(),
    );
    Ok(client)
}

fn parse_visibility(s: &str) -> Result<RoomVisibility> {
    match s {
        "public" => Ok(RoomVisibility::Public),
        "private" => Ok(RoomVisibility::Private),
        other => bail!("unknown visibility '{}' — use public or private", other),
    }
}

fn parse_join_rule(s: &str) -> Result<JoinRule> {
    match s {
        "public" => Ok(JoinRule::Public),
        "invite" => Ok(JoinRule::Invite),
        other => bail!("unknown join rule '{}' — use public or invite", other),
    }
}

fn parse_alert_level(s: &str) -> Result<AlertLevel> {
    match s {
        "test" => Ok(AlertLevel::Test),
        "information" => Ok(AlertLevel::Information),
        "warning" => Ok(AlertLevel::Warning),
        "emergency" => Ok(AlertLevel::Emergency),
        other => bail!("unknown alert level '{}' — use test|information|warning|emergency", other),
    }
}

fn parse_alert_propagation(s: &str) -> Result<AlertPropagation> {
    match s {
        "zone" => Ok(AlertPropagation::Zone),
        "system" => Ok(AlertPropagation::System),
        "federated" => Ok(AlertPropagation::Federated),
        "open" => Ok(AlertPropagation::Open),
        other => bail!("unknown propagation '{}' — use zone|system|federated|open", other),
    }
}

fn url_encode(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}

// ─── Monitor ──────────────────────────────────────────────────────────────────

async fn cmd_monitor(args: crate::cli::MonitorArgs) -> Result<()> {
    use oasis_matrix::MatrixClient;

    // Resolve credentials — each field falls back independently:
    //   1. explicit CLI arg  2. session file  3. environment variable
    let session = crate::config::Session::load().ok();

    let url = args.url
        .or_else(|| session.as_ref().map(|s| s.sis_url.clone()))
        .context("No SIS URL — pass --url or run `oasis-cli login` first")?;

    let username = args.username
        .or_else(|| session.as_ref().map(|s|
            s.user_id.split(':').next().unwrap_or("root")
                     .trim_start_matches('@')
                     .to_owned()
        ))
        .unwrap_or_else(|| "root".to_owned());

    // Password priority: --password arg → OASIS_CLI_PASSWORD env → OASIS_DEFAULT_PASSWORD env
    let password = args.password
        .or_else(|| std::env::var("OASIS_CLI_PASSWORD").ok().filter(|s| !s.is_empty()))
        .or_else(|| std::env::var("OASIS_DEFAULT_PASSWORD").ok().filter(|s| !s.is_empty()))
        .context(
            "Password required. Pass --password, or set OASIS_CLI_PASSWORD or \
             OASIS_DEFAULT_PASSWORD in .env"
        )?;

    let client = MatrixClient::new(&url)?;
    client.login(&username, &password).await
        .with_context(|| format!("login on {url}"))?;

    let home_server = client.home_server().unwrap_or_else(|| url.clone());

    output::header(&format!("Monitoring {url}"));
    output::info(&format!("Logged in as @{}:{}", username, home_server));
    output::info("Streaming events from all joined rooms. Press Ctrl+C to stop.\n");

    // ── Sync loop ─────────────────────────────────────────────────────────────
    // Initial sync with no timeout — gets current state and the first next_batch token.
    let initial = client.sync(None, 0).await.context("initial sync")?;
    let mut since: Option<String> = initial
        .get("next_batch")
        .and_then(|v| v.as_str())
        .map(str::to_owned);

    loop {
        let resp = match client.sync(since.as_deref(), 5000).await {
            Ok(r) => r,
            Err(e) => {
                output::warn(&format!("Sync error: {e} — retrying…"));
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                continue;
            }
        };

        since = resp.get("next_batch")
            .and_then(|v| v.as_str())
            .map(str::to_owned);

        // Walk joined rooms.
        if let Some(rooms) = resp
            .get("rooms")
            .and_then(|r| r.get("join"))
            .and_then(|j| j.as_object())
        {
            for (room_id, room_data) in rooms {
                // Get room display name from state if available.
                let room_name = room_display_name(room_id, room_data);

                if let Some(timeline) = room_data
                    .get("timeline")
                    .and_then(|t| t.get("events"))
                    .and_then(|e| e.as_array())
                {
                    for event in timeline {
                        print_event(&room_name, event);
                    }
                }
            }
        }
    }
}

fn room_display_name(room_id: &str, room_data: &serde_json::Value) -> String {
    // Look for m.room.name in the state events.
    if let Some(state_events) = room_data
        .get("state")
        .and_then(|s| s.get("events"))
        .and_then(|e| e.as_array())
    {
        for ev in state_events {
            if ev.get("type").and_then(|t| t.as_str()) == Some("m.room.name") {
                if let Some(name) = ev
                    .get("content")
                    .and_then(|c| c.get("name"))
                    .and_then(|n| n.as_str())
                {
                    return name.to_owned();
                }
            }
        }
    }
    // Fallback: shorten the room ID.
    room_id.chars().take(24).collect::<String>() + "…"
}

fn print_event(room_name: &str, event: &serde_json::Value) {
    use colored::Colorize;

    let event_type = event.get("type").and_then(|t| t.as_str()).unwrap_or("unknown");
    let sender = event.get("sender").and_then(|s| s.as_str()).unwrap_or("?");

    // Timestamp — HH:MM:SS.mmm (hours, minutes, seconds, milliseconds)
    let ts = event
        .get("origin_server_ts")
        .and_then(|t| t.as_u64())
        .map(|ms| {
            let secs = ms / 1000;
            let millis = ms % 1000;
            let h = (secs % 86400) / 3600;
            let m = (secs % 3600) / 60;
            let s = secs % 60;
            format!("{h:02}:{m:02}:{s:02}.{millis:03}")
        })
        .unwrap_or_else(|| "--:--:--.---".to_owned());

    let content = event.get("content").cloned().unwrap_or_default();

    match event_type {
        // ── Human-readable message — main output ──────────────────────────────
        "m.room.message" => {
            let body = content
                .get("body")
                .and_then(|b| b.as_str())
                .unwrap_or("");

            // Colour by content prefix.
            let formatted = if body.contains("[EMERGENCY]") {
                body.red().bold().to_string()
            } else if body.contains("[WARNING]") {
                body.yellow().bold().to_string()
            } else if body.contains("[SYSTEM]") || body.contains("[FEDERATED]") || body.contains("[OPEN ALERT]") {
                body.magenta().bold().to_string()
            } else if body.contains("[CDM]") {
                body.cyan().to_string()
            } else if body.contains("[NOTE]") {
                body.bright_black().to_string()
            } else if body.contains("[MEMBERSHIP]") {
                body.blue().to_string()
            } else {
                body.white().to_string()
            };

            println!(
                "{} {} {} {}",
                ts.bright_black(),
                format!("[{room_name}]").green().bold(),
                format!("{sender}:").bright_black(),
                formatted,
            );
        }

        // ── DEMP custom event — show as compact metadata line ─────────────────
        "oasis.alert" => {
            let alert_id = content.get("alert_id").and_then(|v| v.as_str()).unwrap_or("?");
            let level    = content.get("level").and_then(|v| v.as_str()).unwrap_or("?");
            let status   = content.get("status").and_then(|v| v.as_str()).unwrap_or("?");
            println!(
                "{} {} {} {}",
                ts.bright_black(),
                format!("[{room_name}]").green().bold(),
                "oasis.alert".bright_black(),
                format!("id={alert_id} level={level} status={status}").bright_black(),
            );
        }

        // ── Room membership changes ───────────────────────────────────────────
        "m.room.member" => {
            let membership = content.get("membership").and_then(|v| v.as_str()).unwrap_or("?");
            let display_name = content.get("displayname").and_then(|v| v.as_str()).unwrap_or(sender);
            if membership == "join" || membership == "leave" {
                println!(
                    "{} {} {} {}",
                    ts.bright_black(),
                    format!("[{room_name}]").green().bold(),
                    "→".bright_black(),
                    format!("{display_name} {membership}").bright_black(),
                );
            }
        }

        // ── Everything else — suppress ────────────────────────────────────────
        _ => {}
    }
}
