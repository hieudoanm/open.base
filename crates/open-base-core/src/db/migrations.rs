//! Versioned, repeatable collection migrations and seed-data application.

use chrono::Utc;
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

use super::*;
use crate::models::*;

/// Exports collection definitions plus all current records as seed data.
/// Bucket/file bytes are deliberately outside schema migrations; use
/// `/api/export` for full application transfer.
pub fn export_migration(conn: &Connection, name: &str) -> Result<MigrationFile> {
    let collections = list_collections(conn)?;
    let mut records = std::collections::HashMap::new();
    for collection in &collections {
        let page = list_records(conn, &collection.name, 1, 1_000_000, "")?;
        records.insert(collection.name.clone(), page.records);
    }
    Ok(MigrationFile {
        version: MIGRATION_FORMAT_VERSION,
        name: name.to_string(),
        collections,
        records,
        created_at: Utc::now().to_rfc3339(),
    })
}

fn migration_hash(file: &MigrationFile) -> String {
    let mut clone = file.clone();
    // `created_at` is provenance metadata, not schema content. Excluding it
    // makes exporting the same unchanged schema produce the same migration.
    clone.created_at.clear();
    let payload = serde_json::to_vec(&clone).unwrap_or_default();
    hex::encode(Sha256::digest(payload))
}

/// Applies a migration repeatably: missing collections are created, changed
/// schemas are migrated through the normal schema synchronizer, rules are
/// reconciled, and seed records are inserted only when their IDs do not exist.
pub fn apply_migration(conn: &Connection, file: &MigrationFile) -> Result<MigrationSummary> {
    if file.version > MIGRATION_FORMAT_VERSION {
        return Err(AppError::BadRequest(format!(
            "migration format version {} is newer than supported version {}",
            file.version, MIGRATION_FORMAT_VERSION
        )));
    }
    let hash = migration_hash(file);
    if migration_hash_exists(conn, &hash)? {
        return Ok(MigrationSummary {
            already_applied: true,
            ..MigrationSummary::default()
        });
    }

    let mut summary = MigrationSummary::default();
    for collection in &file.collections {
        validate_schema(&collection.schema)?;
        match get_collection(conn, &collection.name)? {
            None => {
                insert_collection(conn, &collection.name, &collection.schema)?;
                create_collection_table(conn, &collection.name, &collection.schema)?;
                summary.collections_created += 1;
            }
            Some(existing) => {
                if existing.schema != collection.schema {
                    update_collection(conn, &collection.name, Some(&collection.schema))?;
                    summary.collections_updated += 1;
                }
            }
        }
        let rules = CollectionRules {
            list_rule: collection.list_rule.clone(),
            view_rule: collection.view_rule.clone(),
            create_rule: collection.create_rule.clone(),
            update_rule: collection.update_rule.clone(),
            delete_rule: collection.delete_rule.clone(),
        };
        update_collection_rules(conn, &collection.name, &rules)?;
    }

    for (collection, records) in &file.records {
        if get_collection(conn, collection)?.is_none() {
            return Err(AppError::BadRequest(format!(
                "seed data references unknown collection '{collection}'"
            )));
        }
        for record in records {
            if get_record(conn, collection, &record.id)?.is_none() {
                insert_record(conn, collection, &record.id, &record.data)?;
                summary.seed_records += 1;
            }
        }
    }

    let id = uuid::Uuid::new_v4().to_string();
    let payload = serde_json::to_string(file).unwrap_or_else(|_| "{}".into());
    conn.execute(
        "INSERT INTO _migrations (id, name, version, hash, payload, applied_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            id,
            if file.name.is_empty() { "migration" } else { &file.name },
            file.version,
            hash,
            payload,
            Utc::now().to_rfc3339()
        ],
    )
    .map_err(|e| AppError::Internal(format!("record migration: {e}")))?;
    summary.migration_id = id;
    Ok(summary)
}

fn migration_hash_exists(conn: &Connection, hash: &str) -> Result<bool> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM _migrations WHERE hash = ?1",
            params![hash],
            |row| row.get(0),
        )
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(count > 0)
}

pub fn list_migrations(conn: &Connection) -> Result<Vec<MigrationRecord>> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, version, hash, applied_at FROM _migrations ORDER BY applied_at DESC",
        )
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let rows = stmt
        .query_map([], |row| {
            Ok(MigrationRecord {
                id: row.get(0)?,
                name: row.get(1)?,
                version: row.get(2)?,
                hash: row.get(3)?,
                applied_at: row.get(4)?,
            })
        })
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| AppError::Internal(e.to_string()))?);
    }
    Ok(out)
}
