//! Matrix authentication — login, logout, register.
//! Uses Matrix Client-Server API v3.

use crate::{client::MatrixClient, error::MatrixError};
use serde::{Deserialize, Serialize};

// ─── Login ────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct LoginRequest<'a> {
    #[serde(rename = "type")]
    type_: &'static str,
    user: &'a str,
    password: &'a str,
}

#[derive(Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub user_id: String,
    pub home_server: String,
    pub device_id: String,
}

impl MatrixClient {
    /// Authenticate with username/password.
    /// Stores the access token internally.
    pub async fn login(&self, username: &str, password: &str) -> Result<LoginResponse, MatrixError> {
        let body = LoginRequest {
            type_: "m.login.password",
            user: username,
            password,
        };
        let resp: LoginResponse = self
            .post_unauth("/_matrix/client/v3/login", &body)
            .await?;
        self.set_auth(
            resp.access_token.clone(),
            resp.user_id.clone(),
            resp.home_server.clone(),
            resp.device_id.clone(),
        );
        Ok(resp)
    }

    /// Invalidate the current access token on the server and clear local state.
    pub async fn logout(&self) -> Result<(), MatrixError> {
        let _: serde_json::Value = self
            .post("/_matrix/client/v3/logout", &serde_json::json!({}))
            .await?;
        self.clear_auth();
        Ok(())
    }
}

// ─── Register ─────────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct RegisterRequest<'a> {
    username: &'a str,
    password: &'a str,
    auth: DummyAuth,
}

#[derive(Serialize)]
struct DummyAuth {
    #[serde(rename = "type")]
    type_: &'static str,
}

#[derive(Deserialize)]
pub struct RegisterResponse {
    pub user_id: String,
    pub home_server: Option<String>,
}

impl MatrixClient {
    /// Register a new user on the SIS.
    /// Works when Synapse has enable_registration and
    /// enable_registration_without_verification set to true.
    pub async fn register_user(
        &self,
        username: &str,
        password: &str,
    ) -> Result<RegisterResponse, MatrixError> {
        let body = RegisterRequest {
            username,
            password,
            auth: DummyAuth { type_: "m.login.dummy" },
        };
        self.post_unauth("/_matrix/client/v3/register", &body).await
    }
}
