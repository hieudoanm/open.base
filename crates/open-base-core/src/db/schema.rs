use chrono::Utc;
use rusqlite::{Connection, params};
use std::collections::HashMap;

use super::*;
use crate::models::*;

fn quote_ident(ident: &str) -> String {
    format!("\"{}\"", ident.replace('"', "\"\""))
}

pub(crate) fn data_table_ident(collection: &str) -> String {
    quote_ident(&format!("_data_{collection}"))
}

pub(crate) fn field_ident(field: &str) -> String {
    quote_ident(field)
}

fn json_path(field: &str) -> String {
    format!("$.\"{}\"", field.replace('\\', "\\\\").replace('"', "\\\""))
}

fn index_ident_part(ident: &str) -> String {
    ident
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

fn schema_index_name(collection: &str, field: &str) -> String {
    format!(
        "idx_{}_{}",
        index_ident_part(collection),
        index_ident_part(field)
    )
}

/// Creates the SQLite indexes declared by rich schema metadata. `unique`
/// implies an index; `index` creates a non-unique lookup index.
pub fn create_schema_indexes(conn: &Connection, collection: &str, schema: &str) -> Result<()> {
    let fields = parse_schema_fields(schema)?;
    for field in fields {
        if !field.index && !field.unique {
            continue;
        }
        let unique = if field.unique { "UNIQUE " } else { "" };
        let sql = format!(
            "CREATE {unique}INDEX IF NOT EXISTS {} ON {} ({})",
            quote_ident(&schema_index_name(collection, &field.name)),
            data_table_ident(collection),
            field_ident(&field.name),
        );
        conn.execute(&sql, []).map_err(|e| {
            AppError::Internal(format!(
                "create index for {}.{}: {e}",
                collection, field.name
            ))
        })?;
    }
    Ok(())
}

/// Drops OpenBase-generated indexes for one collection. Used before schema
/// migrations so removed/changed index metadata does not linger.
pub fn drop_schema_indexes(conn: &Connection, collection: &str) -> Result<()> {
    let prefix = format!("idx_{}_", index_ident_part(collection));
    let table = format!("_data_{collection}");
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = ?1 AND name LIKE ?2")
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let names = stmt
        .query_map(params![table, format!("{prefix}%")], |row| {
            row.get::<_, String>(0)
        })
        .map_err(|e| AppError::Internal(e.to_string()))?
        .filter_map(|r| r.ok())
        .collect::<Vec<_>>();
    for name in names {
        conn.execute(&format!("DROP INDEX IF EXISTS {}", quote_ident(&name)), [])
            .map_err(|e| AppError::Internal(format!("drop index {name}: {e}")))?;
    }
    Ok(())
}

pub fn create_collection_table(conn: &Connection, name: &str, schema: &str) -> Result<()> {
    let sql = format!(
        "CREATE TABLE IF NOT EXISTS {} (
            id         TEXT PRIMARY KEY,
            data       TEXT NOT NULL DEFAULT '{{}}',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        data_table_ident(name)
    );
    conn.execute(&sql, [])
        .map_err(|e| AppError::Internal(format!("create table: {e}")))?;
    for (field, sql_type) in get_schema_fields(schema) {
        let alter = format!(
            "ALTER TABLE {} ADD COLUMN {} {sql_type}",
            data_table_ident(name),
            field_ident(&field)
        );
        conn.execute(&alter, [])
            .map_err(|e| AppError::Internal(format!("add column: {e}")))?;
    }
    create_schema_indexes(conn, name, schema)?;
    crate::db::ensure_fts_index(conn, name)
}

pub fn get_schema_fields(schema: &str) -> Vec<(String, String)> {
    let Ok(fields) = parse_schema_fields(schema) else {
        return vec![];
    };
    fields
        .into_iter()
        .map(|field| {
            let sql_type = match field.type_name.as_str() {
                "string" | "email" | "url" | "relation" => "TEXT",
                "number" => "REAL",
                "integer" => "INTEGER",
                "boolean" => "INTEGER",
                "array" | "object" => "TEXT",
                _ => "TEXT",
            };
            (field.name, sql_type.to_string())
        })
        .collect()
}

pub fn migrate_collection_schema(
    conn: &Connection,
    name: &str,
    old_schema: &str,
    new_schema: &str,
) -> Result<()> {
    let old_fields: HashMap<String, String> = get_schema_fields(old_schema).into_iter().collect();
    let new_fields: HashMap<String, String> = get_schema_fields(new_schema).into_iter().collect();
    for (field, sql_type) in &new_fields {
        if !old_fields.contains_key(field) {
            let alter = format!(
                "ALTER TABLE {} ADD COLUMN {} {sql_type}",
                data_table_ident(name),
                field_ident(field)
            );
            conn.execute(&alter, [])
                .map_err(|e| AppError::Internal(format!("add column: {e}")))?;
        }
    }
    for field in old_fields.keys() {
        if !new_fields.contains_key(field) {
            let alter = format!(
                "ALTER TABLE {} DROP COLUMN {}",
                data_table_ident(name),
                field_ident(field)
            );
            conn.execute(&alter, [])
                .map_err(|e| AppError::Internal(format!("drop column: {e}")))?;
        }
    }
    drop_schema_indexes(conn, name)?;
    create_schema_indexes(conn, name, new_schema)?;
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE _collections SET schema = ?1, updated_at = ?2 WHERE name = ?3",
        params![new_schema, now, name],
    )
    .map_err(|e| AppError::Internal(format!("update collection schema: {e}")))?;
    Ok(())
}

pub fn update_collection(
    conn: &Connection,
    name: &str,
    schema: Option<&str>,
) -> Result<Collection> {
    let existing =
        get_collection(conn, name)?.ok_or_else(|| AppError::NotFound("not found".into()))?;
    if let Some(new_schema) = schema
        && !new_schema.is_empty()
        && new_schema != existing.schema
    {
        migrate_collection_schema(conn, name, &existing.schema, new_schema)?;
    }
    get_collection(conn, name)?
        .ok_or_else(|| AppError::Internal("collection not found after update".into()))
}

pub fn sync_schema_columns(
    conn: &Connection,
    collection: &str,
    id: &str,
    schema: &str,
) -> Result<()> {
    if schema.is_empty() || schema == "{}" {
        return Ok(());
    }
    let fields = get_schema_fields(schema);
    if fields.is_empty() {
        return Ok(());
    }
    // Identifiers cannot be SQL parameters, so quote them explicitly. JSON
    // paths are parameters and use JSON-string quoting, which supports spaces,
    // punctuation and quotes in schema field names without SQL interpolation.
    for (field, _) in fields {
        let sql = format!(
            "UPDATE {} SET {} = json_extract(data, ?1) WHERE id = ?2",
            data_table_ident(collection),
            field_ident(&field)
        );
        conn.execute(&sql, params![json_path(&field), id])
            .map_err(|e| AppError::Internal(format!("sync columns: {e}")))?;
    }
    Ok(())
}

pub fn build_search_clause(search: &str) -> Option<(String, Vec<String>)> {
    let words: Vec<String> = search
        .split_whitespace()
        .filter(|w| !w.is_empty())
        .map(|w| format!("%{}%", w))
        .collect();
    if words.is_empty() {
        return None;
    }
    let clause = words
        .iter()
        .enumerate()
        .map(|(i, _)| format!("data LIKE ?{}", i + 1))
        .collect::<Vec<_>>()
        .join(" AND ");
    Some((clause, words))
}

pub(crate) fn ensure_column(
    conn: &Connection,
    table: &str,
    column: &str,
    decl: &str,
) -> Result<()> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let exists = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| AppError::Internal(e.to_string()))?
        .filter_map(|r| r.ok())
        .any(|name| name == column);
    if !exists {
        conn.execute(
            &format!("ALTER TABLE {table} ADD COLUMN {column} {decl}"),
            [],
        )
        .map_err(|e| AppError::Internal(format!("add column {table}.{column}: {e}")))?;
    }
    Ok(())
}
