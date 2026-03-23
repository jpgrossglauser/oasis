//! Matrix user administration — wraps the Synapse Admin API.

use crate::{client::MatrixClient, error::MatrixError};
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
struct ImpersonateResponse {
    access_token: String,
}

impl MatrixClient {
    /// Obtain a short-lived access token for `user_id` via the Synapse admin API.
    ///
    /// Uses a raw reqwest call (not `self.post`) so that the response token is
    /// never confused with the admin client's own token.
    pub async fn impersonate_user(&self, user_id: &str) -> Result<String, MatrixError> {
        let admin_token = self
            .auth
            .read()
            .unwrap()
            .access_token
            .clone()
            .ok_or(MatrixError::NotAuthenticated)?;

        let path = format!(
            "/_synapse/admin/v1/users/{}/login",
            urlencoding::encode(user_id)
        );
        let url = self.url(&path);

        // Set valid_until_ms to 60 seconds from now so the impersonated session
        // is short-lived and does not persist beyond the join operation.
        let valid_until_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
            + 60_000;

        let resp = self
            .http
            .post(url)
            .header("Authorization", format!("Bearer {admin_token}"))
            .json(&json!({ "valid_until_ms": valid_until_ms }))
            .send()
            .await?;

        if resp.status().is_success() {
            let body: ImpersonateResponse = resp.json().await?;
            Ok(body.access_token)
        } else {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            Err(MatrixError::Api { status, body })
        }
    }

    /// Exempt `user_id` from Synapse rate limiting via the Admin API.
    /// Setting messages_per_second and burst_count to 0 means unlimited.
    pub async fn override_ratelimit(&self, user_id: &str) -> Result<(), MatrixError> {
        let path = format!(
            "/_synapse/admin/v1/users/{}/override_ratelimit",
            urlencoding::encode(user_id)
        );
        let admin_token = self
            .auth.read().unwrap()
            .access_token.clone()
            .ok_or(MatrixError::NotAuthenticated)?;
        let resp = self.http
            .post(self.url(&path))
            .header("Authorization", format!("Bearer {admin_token}"))
            .json(&serde_json::json!({"messages_per_second": 0, "burst_count": 0}))
            .send().await?;
        if resp.status().is_success() {
            Ok(())
        } else {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            Err(MatrixError::Api { status, body })
        }
    }

    /// Invite `user_id` to `room_id` then impersonate them to auto-join.
    pub async fn add_entity_to_zone(
        &self,
        user_id: &str,
        room_id: &str,
        remote_client: Option<&MatrixClient>,
    ) -> Result<(), MatrixError> {
        // Step 1: Invite using the admin token.
        self.invite_user(room_id, user_id).await?;

        // Step 2: Impersonate on the appropriate SIS.
        let actor = remote_client.unwrap_or(self);
        let entity_token = actor.impersonate_user(user_id).await?;

        // Step 3: Join the room using the entity's token — raw request,
        // never touching actor's own AuthState.
        let path = format!(
            "/_matrix/client/v3/join/{}",
            urlencoding::encode(room_id)
        );
        let resp = actor
            .http
            .post(actor.url(&path))
            .header("Authorization", format!("Bearer {entity_token}"))
            .json(&json!({}))
            .send()
            .await?;

        if resp.status().is_success() {
            Ok(())
        } else {
            let status = resp.status().as_u16();
            let body = resp.text().await.unwrap_or_default();
            Err(MatrixError::Api { status, body })
        }
    }
}

// ─── DEMP metadata event type constants ──────────────────────────────────────

pub mod event_types {
    pub const DEMP_ZONE: &str = "oasis.zone";
    pub const DEMP_ENTITY: &str = "oasis.entity";
    pub const DEMP_DEVICE: &str = "oasis.device";
    pub const DEMP_ALERT: &str = "oasis.alert";
}

mod urlencoding {
    pub fn encode(s: &str) -> String {
        url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
    }
}
