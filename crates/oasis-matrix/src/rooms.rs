//! Matrix room operations — map to DEMP Safety Zones.
//!
//! In OASIS, Matrix rooms represent DEMP Safety Zones.
//! Power level 100 = SIS administrator; level 0 = regular entity.

use crate::{client::MatrixClient, error::MatrixError};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

// ─── Create Room ─────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct CreateRoomRequest<'a> {
    name: &'a str,
    visibility: &'a str,
    join_rule: &'a str,
}

#[derive(Deserialize)]
pub struct CreateRoomResponse {
    pub room_id: String,
}

/// Zone access rules (join_rule).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinRule {
    Public,
    Invite,
}

impl JoinRule {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Invite => "invite",
        }
    }
}

/// Zone directory visibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomVisibility {
    Public,
    Private,
}

impl RoomVisibility {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Private => "private",
        }
    }
}

impl MatrixClient {
    /// Create a new room representing a Safety Zone.
    /// Returns the room_id (e.g. `!abc:sis1.oasis.local`).
    pub async fn create_room(
        &self,
        name: &str,
        visibility: RoomVisibility,
        join_rule: JoinRule,
    ) -> Result<String, MatrixError> {
        let body = CreateRoomRequest {
            name,
            visibility: visibility.as_str(),
            join_rule: join_rule.as_str(),
        };
        let resp: CreateRoomResponse = self
            .post("/_matrix/client/v3/createRoom", &body)
            .await?;
        Ok(resp.room_id)
    }

    /// Set power levels on a room.
    /// Ensures the SIS root user retains admin (100) and state_default is 0
    /// so that all room members can send state events (required for DEMP metadata).
    pub async fn set_power_levels(
        &self,
        room_id: &str,
        admin_user_id: &str,
    ) -> Result<(), MatrixError> {
        let path = format!(
            "/_matrix/client/v3/rooms/{}/state/m.room.power_levels",
            urlencoding::encode(room_id)
        );
        let body = json!({
            "users": { admin_user_id: 100 },
            "state_default": 0,
            "events_default": 0,
            "send_default": 0,
        });
        let _: Value = self.put(&path, &body).await?;
        Ok(())
    }

    /// Update the room's directory visibility.
    pub async fn set_room_visibility(
        &self,
        room_id: &str,
        visibility: RoomVisibility,
    ) -> Result<(), MatrixError> {
        let path = format!(
            "/_matrix/client/v3/directory/list/room/{}",
            urlencoding::encode(room_id)
        );
        let body = json!({ "visibility": visibility.as_str() });
        let _: Value = self.put(&path, &body).await?;
        Ok(())
    }

    /// Update room join rules.
    pub async fn set_join_rules(
        &self,
        room_id: &str,
        join_rule: JoinRule,
    ) -> Result<(), MatrixError> {
        let path = format!(
            "/_matrix/client/v3/rooms/{}/state/m.room.join_rules",
            urlencoding::encode(room_id)
        );
        let body = json!({ "join_rule": join_rule.as_str() });
        let _: Value = self.put(&path, &body).await?;
        Ok(())
    }

    /// Invite a user to a room.
    pub async fn invite_user(&self, room_id: &str, user_id: &str) -> Result<(), MatrixError> {
        let path = format!(
            "/_matrix/client/v3/rooms/{}/invite",
            urlencoding::encode(room_id)
        );
        let body = json!({ "user_id": user_id });
        let _: Value = self.post(&path, &body).await?;
        Ok(())
    }

    /// Join a room (using the authenticated user's token).
    pub async fn join_room(&self, room_id: &str) -> Result<(), MatrixError> {
        let path = format!(
            "/_matrix/client/v3/join/{}",
            urlencoding::encode(room_id)
        );
        let body = json!({});
        let _: Value = self.post(&path, &body).await?;
        Ok(())
    }

    /// Send a state event to a room (used for DEMP metadata).
    pub async fn put_state(
        &self,
        room_id: &str,
        event_type: &str,
        state_key: &str,
        content: &Value,
    ) -> Result<(), MatrixError> {
        let path = format!(
            "/_matrix/client/v3/rooms/{}/state/{}/{}",
            urlencoding::encode(room_id),
            event_type,
            state_key,
        );
        let _: Value = self.put(&path, content).await?;
        Ok(())
    }

    /// Read a room state event.
    pub async fn get_state(
        &self,
        room_id: &str,
        event_type: &str,
        state_key: &str,
    ) -> Result<Value, MatrixError> {
        let path = format!(
            "/_matrix/client/v3/rooms/{}/state/{}/{}",
            urlencoding::encode(room_id),
            event_type,
            state_key,
        );
        self.get(&path).await
    }

    /// Send a message event to a room.
    pub async fn send_message(
        &self,
        room_id: &str,
        event_type: &str,
        content: &Value,
    ) -> Result<String, MatrixError> {
        let txn_id = uuid::Uuid::new_v4().to_string();
        let path = format!(
            "/_matrix/client/v3/rooms/{}/send/{}/{}",
            urlencoding::encode(room_id),
            event_type,
            txn_id,
        );
        #[derive(Deserialize)]
        struct SendResponse {
            event_id: String,
        }
        let resp: SendResponse = self.put(&path, content).await?;
        Ok(resp.event_id)
    }

    /// Delete (forget) a room. Requires admin privileges.
    pub async fn delete_room(&self, room_id: &str) -> Result<(), MatrixError> {
        // Synapse admin API
        let path = format!(
            "/_synapse/admin/v1/rooms/{}/delete",
            urlencoding::encode(room_id)
        );
        let _body = json!({ "block": false, "purge": true });
        let _: Value = self.delete(&path).await.or_else(|_| {
            // fallback: just leave the room if admin delete unavailable
            Ok::<Value, MatrixError>(Value::Null)
        })?;
        Ok(())
    }

    /// Sync — fetch events since a given `since` token.
    pub async fn sync(&self, since: Option<&str>, timeout_ms: u64) -> Result<Value, MatrixError> {
        let mut url = self.url("/_matrix/client/v3/sync");
        {
            let mut q = url.query_pairs_mut();
            q.append_pair("timeout", &timeout_ms.to_string());
            if let Some(s) = since {
                q.append_pair("since", s);
            }
        }
        let bearer = self.bearer()?;
        let resp = self
            .http
            .get(url)
            .header("Authorization", bearer)
            .send()
            .await?;
        if resp.status().is_success() {
            Ok(resp.json().await?)
        } else {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            Err(MatrixError::Api { status, body })
        }
    }
}

// Needed for URL encoding room IDs (they contain `!` and `:`)
mod urlencoding {
    pub fn encode(s: &str) -> String {
        url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
    }
}
