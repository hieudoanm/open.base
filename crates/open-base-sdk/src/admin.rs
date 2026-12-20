//! Administrative schema tooling: versioned migrations, seeds and typegen.

use serde_json::Value;

use crate::error::Result;
use crate::http::{HttpClient, json_body};
use crate::types::{MigrationRecord, MigrationSummary, TypeScriptTypes};

/// Administrative schema/tooling client.
#[derive(Debug, Clone)]
pub struct AdminClient {
    http: HttpClient,
}

impl AdminClient {
    pub(crate) fn new(http: HttpClient) -> Self {
        AdminClient { http }
    }

    /// Lists migrations already recorded on the server.
    pub async fn migrations(&self) -> Result<Vec<MigrationRecord>> {
        self.http.get("/api/migrations").await
    }

    /// Exports the current collections (and optionally seed records) as a
    /// versioned migration document.
    pub async fn export_migration(&self) -> Result<Value> {
        self.http.get("/api/migrations/export").await
    }

    /// Applies a migration document exported by this or another OpenBase
    /// instance. Existing seed IDs are skipped, making repeated applies safe.
    pub async fn apply_migration(&self, migration: Value) -> Result<MigrationSummary> {
        self.http
            .post("/api/migrations/apply", json_body(migration))
            .await
    }

    /// Generates TypeScript interfaces for the current collection schemas.
    pub async fn typescript_types(&self) -> Result<TypeScriptTypes> {
        self.http.get("/api/types/typescript").await
    }
}
