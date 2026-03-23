//! Core Matrix HTTP client.
//!
//! Uses the Matrix Client-Server API v3 endpoints throughout.
//! (The legacy r0 path prefix is intentionally avoided.)

use crate::error::MatrixError;
use reqwest::{Client, Response};
use serde::de::DeserializeOwned;
use std::sync::{Arc, RwLock};
use tracing::debug;
use url::Url;

/// Shared authentication state.
#[derive(Debug, Clone, Default)]
pub struct AuthState {
    pub access_token: Option<String>,
    pub user_id: Option<String>,
    pub home_server: Option<String>,
    pub device_id: Option<String>,
}

/// Async Matrix/Synapse client.
///
/// Clone-cheap: inner state is Arc-wrapped.
#[derive(Clone)]
pub struct MatrixClient {
    pub http: Client,
    pub(crate) base_url: Url,
    pub(crate) auth: Arc<RwLock<AuthState>>,
}

impl MatrixClient {
    /// Construct a client pointed at a SIS base URL (e.g. `http://sis1.oasis.local:8000`).
    pub fn new(base_url: &str) -> Result<Self, MatrixError> {
        let base_url = Url::parse(base_url)?;
        Ok(Self {
            http: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()
                .map_err(MatrixError::Http)?,
            base_url,
            auth: Arc::new(RwLock::new(AuthState::default())),
        })
    }

    /// Resolve a Matrix API path against the base URL.
    pub fn url(&self, path: &str) -> Url {
        self.base_url.join(path).expect("path is always valid")
    }

    /// Current access token, if authenticated.
    pub fn access_token(&self) -> Option<String> {
        self.auth.read().unwrap().access_token.clone()
    }

    /// Current user ID (e.g. `@root:sis1.oasis.local`), if authenticated.
    pub fn user_id(&self) -> Option<String> {
        self.auth.read().unwrap().user_id.clone()
    }

    /// Home server domain (e.g. `sis1.oasis.local`), if authenticated.
    pub fn home_server(&self) -> Option<String> {
        self.auth.read().unwrap().home_server.clone()
    }

    /// Store credentials after a successful login.
    pub fn set_auth(&self, token: String, user_id: String, home_server: String, device_id: String) {
        let mut auth = self.auth.write().unwrap();
        auth.access_token = Some(token);
        auth.user_id = Some(user_id);
        auth.home_server = Some(home_server);
        auth.device_id = Some(device_id);
    }

    /// Clear stored credentials.
    pub fn clear_auth(&self) {
        let mut auth = self.auth.write().unwrap();
        *auth = AuthState::default();
    }

    /// Bearer token header value.
    pub(crate) fn bearer(&self) -> Result<String, MatrixError> {
        self.auth
            .read()
            .unwrap()
            .access_token
            .clone()
            .map(|t| format!("Bearer {t}"))
            .ok_or(MatrixError::NotAuthenticated)
    }

    // ─── HTTP helpers ─────────────────────────────────────────────────────────

    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, MatrixError> {
        let url = self.url(path);
        debug!("GET {url}");
        let resp = self
            .http
            .get(url)
            .header("Authorization", self.bearer()?)
            .send()
            .await?;
        Self::parse(resp).await
    }

    pub async fn post<B: serde::Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, MatrixError> {
        let url = self.url(path);
        debug!("POST {url}");
        let resp = self
            .http
            .post(url)
            .header("Authorization", self.bearer()?)
            .json(body)
            .send()
            .await?;
        Self::parse(resp).await
    }

    pub async fn get_unauth<T: DeserializeOwned>(&self, path: &str) -> Result<T, MatrixError> {
        let url = self.url(path);
        debug!("GET (unauth) {url}");
        let resp = self.http.get(url).send().await?;
        Self::parse(resp).await
    }

    pub async fn post_unauth<B: serde::Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, MatrixError> {
        let url = self.url(path);
        debug!("POST (unauth) {url}");
        let resp = self.http.post(url).json(body).send().await?;
        Self::parse(resp).await
    }

    pub async fn put<B: serde::Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, MatrixError> {
        let url = self.url(path);
        debug!("PUT {url}");
        let resp = self
            .http
            .put(url)
            .header("Authorization", self.bearer()?)
            .json(body)
            .send()
            .await?;
        Self::parse(resp).await
    }

    pub async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T, MatrixError> {
        let url = self.url(path);
        debug!("DELETE {url}");
        let resp = self
            .http
            .delete(url)
            .header("Authorization", self.bearer()?)
            .send()
            .await?;
        Self::parse(resp).await
    }

    async fn parse<T: DeserializeOwned>(resp: Response) -> Result<T, MatrixError> {
        let status = resp.status();
        if status.is_success() {
            Ok(resp.json::<T>().await?)
        } else {
            let body = resp.text().await.unwrap_or_default();
            Err(MatrixError::Api { status: status.as_u16(), body })
        }
    }
}
