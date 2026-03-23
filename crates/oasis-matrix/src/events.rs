//! DEMP event sending over Matrix message events.
//!
//! Every DEMP event is sent as:
//!   1. A `oasis.*` custom event — for protocol-aware tooling
//!   2. A plain `m.room.message` (m.text) — visible in any Matrix client

use crate::{client::MatrixClient, error::MatrixError, users::event_types};
use oasis_types::alert::{AlertLevel, AlertPropagation, AlertStatus};
use serde_json::{json, Value};

/// DEMP alert event data.
#[derive(Debug)]
pub struct AlertEvent {
    pub alert_id: String,
    pub name: String,
    pub description: Option<String>,
    pub level: AlertLevel,
    pub status: AlertStatus,
    pub propagation: AlertPropagation,
    pub zone_id: Option<String>,
}

impl MatrixClient {
    // ── Public helpers ────────────────────────────────────────────────────────

    /// Send a DEMP Alert into a Safety Zone room.
    /// Sends both a `oasis.alert` event and a plain `m.text` message.
    pub async fn send_alert(
        &self,
        room_id: &str,
        alert: AlertEvent,
    ) -> Result<String, MatrixError> {
        let level_str = alert.level.to_string().to_uppercase();
        let status_str = alert.status.to_string();
        let prop_str = alert.propagation.to_string();
        let desc = alert.description.clone();

        // DEMP-typed event for tooling.
        let demp_content = json!({
            "alert_id":    alert.alert_id,
            "name":        alert.name,
            "description": desc,
            "level":       level_str,
            "status":      status_str,
            "propagation": prop_str,
            "zone_id":     alert.zone_id,
        });
        self.send_message(room_id, event_types::DEMP_ALERT, &demp_content).await?;

        // Human-readable m.text message.
        let text = format_alert(&alert.name, &desc, &level_str, &prop_str, &status_str);
        self.post_text(room_id, &text).await
    }

    /// Post a plain `m.room.message` (m.text) into a room.
    /// Used by the simulation engine to post human-readable event summaries.
    pub async fn post_text(&self, room_id: &str, text: &str) -> Result<String, MatrixError> {
        let content = json!({
            "msgtype": "m.text",
            "body": text,
        });
        self.send_message(room_id, "m.room.message", &content).await
    }

    // ── Zone / entity / device metadata ───────────────────────────────────────

    /// Set DEMP zone metadata as a room state event.
    pub async fn set_zone_metadata(
        &self,
        room_id: &str,
        metadata: &Value,
    ) -> Result<(), MatrixError> {
        self.put_state(room_id, event_types::DEMP_ZONE, "", metadata).await
    }

    /// Read DEMP zone metadata from a room state event.
    pub async fn get_zone_metadata(&self, room_id: &str) -> Result<Value, MatrixError> {
        self.get_state(room_id, event_types::DEMP_ZONE, "").await
    }

    /// Set DEMP entity metadata in the user's account data.
    pub async fn set_entity_metadata(
        &self,
        user_id: &str,
        metadata: &Value,
    ) -> Result<(), MatrixError> {
        let path = format!(
            "/_matrix/client/v3/user/{}/account_data/{}",
            urlencoding::encode(user_id),
            event_types::DEMP_ENTITY,
        );
        let _: Value = self.put(&path, metadata).await?;
        Ok(())
    }

    /// Set DEMP device metadata in the user's account data.
    pub async fn set_device_metadata(
        &self,
        user_id: &str,
        device_id: &str,
        metadata: &Value,
    ) -> Result<(), MatrixError> {
        let path = format!(
            "/_matrix/client/v3/user/{}/account_data/{}/{}",
            urlencoding::encode(user_id),
            event_types::DEMP_DEVICE,
            device_id,
        );
        let _: Value = self.put(&path, metadata).await?;
        Ok(())
    }
}

// ── Text formatters ───────────────────────────────────────────────────────────
// Each function returns a plain-text string suitable for m.text.
// No HTML — compatible with all Matrix clients.

pub fn format_alert(
    name: &str,
    desc: &Option<String>,
    level: &str,
    propagation: &str,
    status: &str,
) -> String {
    let icon = match level {
        "EMERGENCY"   => "[EMERGENCY]",
        "WARNING"     => "[WARNING]",
        "INFORMATION" => "[INFO]",
        _             => "[TEST]",
    };
    let mut lines = vec![
        format!("{icon} {name}"),
        format!("Level: {level}  |  Status: {status}  |  Scope: {propagation}"),
    ];
    if let Some(d) = desc {
        lines.push(d.clone());
    }
    lines.join("\n")
}

pub fn format_alert_update(alert_id: &str, status: Option<&str>, level: Option<&str>) -> String {
    let mut parts = vec![format!("Alert update: {alert_id}")];
    if let Some(s) = status { parts.push(format!("Status -> {s}")); }
    if let Some(l) = level  { parts.push(format!("Level  -> {l}")); }
    parts.join("  |  ")
}

pub fn format_system_alert(name: &str, desc: &Option<String>, level: &str, status: &str) -> String {
    let mut lines = vec![
        format!("[SYSTEM] {name}"),
        format!("Level: {level}  |  Status: {status}  |  Scope: all zones"),
    ];
    if let Some(d) = desc { lines.push(d.clone()); }
    lines.join("\n")
}

pub fn format_federated_alert(
    name: &str,
    desc: &Option<String>,
    level: &str,
    status: &str,
    cluster_id: &str,
) -> String {
    let mut lines = vec![
        format!("[FEDERATED] {name}"),
        format!("Level: {level}  |  Status: {status}  |  Federation: {cluster_id}"),
    ];
    if let Some(d) = desc { lines.push(d.clone()); }
    lines.join("\n")
}

pub fn format_open_alert(name: &str, desc: &Option<String>, level: &str, status: &str) -> String {
    let mut lines = vec![
        format!("[OPEN ALERT] {name}"),
        format!("Level: {level}  |  Status: {status}  |  Scope: network-wide"),
    ];
    if let Some(d) = desc { lines.push(d.clone()); }
    lines.join("\n")
}

pub fn format_cdm_poll(decision: &str, poll_id: &str) -> String {
    format!("[CDM] Poll started: {decision}  (id: {poll_id})")
}

pub fn format_cdm_vote(entity_id: &str, vote: &str, poll_id: &str) -> String {
    format!("[CDM] {entity_id} voted {vote} on poll {poll_id}")
}

pub fn format_cdm_result(outcome: &str, poll_id: &str) -> String {
    format!("[CDM] Poll {poll_id} result: {outcome}")
}

pub fn format_membership(action: &str, source_id: &str, target_id: &str) -> String {
    format!("[MEMBERSHIP] {source_id} {action} {target_id}")
}

pub fn format_annotation(text: &str) -> String {
    format!("[NOTE] {text}")
}

mod urlencoding {
    pub fn encode(s: &str) -> String {
        url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
    }
}
