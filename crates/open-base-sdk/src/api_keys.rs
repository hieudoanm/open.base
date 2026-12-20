//! Scoped API-key management (`/api/api-keys`).

use serde_json::json;

use crate::error::Result;
use crate::http::{HttpClient, json_body};
use crate::records::url_encode;
use crate::types::{ApiKey, CreatedApiKey};

/// Scoped API keys for machine clients.
#[derive(Debug, Clone)]
pub struct ApiKeysClient {
    http: HttpClient,
}

impl ApiKeysClient {
    pub(crate) fn new(http: HttpClient) -> Self {
        ApiKeysClient { http }
    }

    /// Lists keys owned by the authenticated user.
    pub async fn list(&self) -> Result<Vec<ApiKey>> {
        self.http.get("/api/api-keys").await
    }

    /// Creates a key. `scopes` use the server's scope vocabulary (`records:read`,
    /// `records:write`, `files:read`, …); empty means full user-equivalent access.
    /// The plaintext credential is returned only by this call.
    pub async fn create(
        &self,
        name: &str,
        scopes: &[String],
        expires_in_days: Option<i64>,
    ) -> Result<CreatedApiKey> {
        self.http
            .post(
                "/api/api-keys",
                json_body(json!({
                    "name": name,
                    "scopes": scopes,
                    "expires_in_days": expires_in_days,
                })),
            )
            .await
    }

    /// Revokes a key by id.
    pub async fn revoke(&self, id: &str) -> Result<()> {
        self.http
            .delete(&format!("/api/api-keys/{}", url_encode(id)))
            .await
    }
}
