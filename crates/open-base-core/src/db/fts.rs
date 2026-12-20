//! SQLite FTS5 full-text search for collection records.
//!
//! Each collection gets a `_fts_{collection}` virtual table containing one
//! flattened text document per record. Writes keep the index synchronized;
//! lazy rebuilding supports databases created before FTS existed.

use rusqlite::{Connection, params};
use serde_json::Value;

use super::*;
use crate::models::*;

fn quote_ident(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

fn fts_table(collection: &str) -> String {
    format!("_fts_{collection}")
}

fn flatten_json(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(s) => out.push(s.clone()),
        Value::Number(n) => out.push(n.to_string()),
        Value::Bool(b) => out.push(b.to_string()),
        Value::Array(items) => items.iter().for_each(|v| flatten_json(v, out)),
        Value::Object(map) => {
            for (key, value) in map {
                out.push(key.clone());
                flatten_json(value, out);
            }
        }
        Value::Null => {}
    }
}

pub fn search_document(data: &Value) -> String {
    let mut parts = Vec::new();
    flatten_json(data, &mut parts);
    parts.join(" ")
}

fn fts_exists(conn: &Connection, collection: &str) -> Result<bool> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            params![fts_table(collection)],
            |row| row.get(0),
        )
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(count > 0)
}

/// Creates the FTS table if needed, rebuilding it when it is newly created.
pub fn ensure_fts_index(conn: &Connection, collection: &str) -> Result<()> {
    if fts_exists(conn, collection)? {
        return Ok(());
    }
    let sql = format!(
        "CREATE VIRTUAL TABLE {} USING fts5(id UNINDEXED, body)",
        quote_ident(&fts_table(collection))
    );
    conn.execute(&sql, [])
        .map_err(|e| AppError::Internal(format!("create fts index for {collection}: {e}")))?;
    rebuild_fts_index(conn, collection)
}

/// Rebuilds one collection index from the authoritative JSON rows.
pub fn rebuild_fts_index(conn: &Connection, collection: &str) -> Result<()> {
    let fts = quote_ident(&fts_table(collection));
    conn.execute(&format!("DELETE FROM {fts}"), [])
        .map_err(|e| AppError::Internal(format!("clear fts index for {collection}: {e}")))?;
    let data_table = quote_ident(&format!("_data_{collection}"));
    let mut stmt = conn
        .prepare(&format!("SELECT id, data FROM {data_table}"))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let rows = stmt
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|e| AppError::Internal(e.to_string()))?
        .filter_map(|r| r.ok())
        .collect::<Vec<_>>();
    for (id, raw) in rows {
        let data: Value = serde_json::from_str(&raw).unwrap_or_else(|_| serde_json::json!({}));
        conn.execute(
            &format!("INSERT INTO {fts} (id, body) VALUES (?1, ?2)"),
            params![id, search_document(&data)],
        )
        .map_err(|e| AppError::Internal(format!("populate fts index for {collection}: {e}")))?;
    }
    Ok(())
}

pub fn fts_upsert_record(
    conn: &Connection,
    collection: &str,
    id: &str,
    data: &Value,
) -> Result<()> {
    ensure_fts_index(conn, collection)?;
    let fts = quote_ident(&fts_table(collection));
    conn.execute(&format!("DELETE FROM {fts} WHERE id = ?1"), params![id])
        .map_err(|e| AppError::Internal(format!("update fts index for {collection}: {e}")))?;
    conn.execute(
        &format!("INSERT INTO {fts} (id, body) VALUES (?1, ?2)"),
        params![id, search_document(data)],
    )
    .map_err(|e| AppError::Internal(format!("update fts index for {collection}: {e}")))?;
    Ok(())
}

pub fn fts_delete_record(conn: &Connection, collection: &str, id: &str) -> Result<()> {
    ensure_fts_index(conn, collection)?;
    let fts = quote_ident(&fts_table(collection));
    conn.execute(&format!("DELETE FROM {fts} WHERE id = ?1"), params![id])
        .map_err(|e| AppError::Internal(format!("delete fts row for {collection}: {e}")))?;
    Ok(())
}

fn fts_query(search: &str) -> Option<String> {
    let terms: Vec<String> = search
        .split_whitespace()
        .map(|word| {
            word.chars()
                .filter(|c| c.is_alphanumeric() || *c == '_')
                .collect::<String>()
        })
        .filter(|word| !word.is_empty())
        .map(|word| format!("{word}*"))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

/// Returns a WHERE clause and parameters for full-text search. Falls back to
/// the legacy substring clause only when no searchable terms remain.
pub fn search_clause(
    conn: &Connection,
    collection: &str,
    search: &str,
) -> Result<Option<(String, Vec<String>)>> {
    if search.trim().is_empty() {
        return Ok(None);
    }
    if let Some(query) = fts_query(search) {
        ensure_fts_index(conn, collection)?;
        let table = quote_ident(&fts_table(collection));
        return Ok(Some((
            format!("id IN (SELECT id FROM {table} WHERE {table} MATCH ?1)"),
            vec![query],
        )));
    }
    Ok(build_search_clause(search))
}
