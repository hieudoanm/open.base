use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::*;

pub const MIGRATION_FORMAT_VERSION: i64 = 1;

/// Versioned, repeatable schema/seed snapshot. `records` is intentionally
/// named rather than hidden inside export data: applying a migration treats
/// those rows as seed data and skips IDs that already exist.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MigrationFile {
    #[serde(default = "default_migration_version")]
    pub version: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub collections: Vec<Collection>,
    #[serde(default)]
    pub records: HashMap<String, Vec<Record>>,
    #[serde(default)]
    pub created_at: String,
}

fn default_migration_version() -> i64 {
    MIGRATION_FORMAT_VERSION
}

#[derive(Debug, Default, Serialize)]
pub struct MigrationSummary {
    pub collections_created: i64,
    pub collections_updated: i64,
    pub seed_records: i64,
    pub migration_id: String,
    pub already_applied: bool,
}

#[derive(Debug, Serialize)]
pub struct MigrationRecord {
    pub id: String,
    pub name: String,
    pub version: i64,
    pub hash: String,
    pub applied_at: String,
}
