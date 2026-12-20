use chrono::Utc;
use rusqlite::{Connection, params};
use serde_json::Value;

use super::*;
use crate::models::*;

pub fn insert_record(
    conn: &Connection,
    collection: &str,
    id: &str,
    data: &Value,
) -> Result<Record> {
    // Schema validation lives here so every write path — REST, batch, MCP,
    // import — enforces the collection schema, not just the HTTP handlers.
    validate_record_document(data)?;
    let col = get_collection(conn, collection)?;
    let mut data = data.clone();
    if let Some(col) = &col
        && col.schema != "{}"
    {
        apply_schema_defaults(&mut data, &col.schema);
        validate_data(&data, &col.schema)?;
        validate_record_constraints(conn, collection, &col.schema, &data, None)?;
    }
    let now = Utc::now().to_rfc3339();
    let raw = data.to_string();
    let sql = format!(
        "INSERT INTO {} (id, data, created_at, updated_at) VALUES (?1, ?2, ?3, ?4)",
        super::schema::data_table_ident(collection)
    );
    conn.execute(&sql, params![id, raw, now, now])
        .map_err(|e| {
            if e.to_string().contains("UNIQUE") {
                AppError::Conflict("record with this id already exists".into())
            } else {
                AppError::Internal(format!("insert record: {e}"))
            }
        })?;
    if let Some(col) = &col
        && col.schema != "{}"
    {
        sync_schema_columns(conn, collection, id, &col.schema)?;
    }
    fts_upsert_record(conn, collection, id, &data)?;
    Ok(Record {
        id: id.to_string(),
        data,
        created_at: now.clone(),
        updated_at: now,
    })
}

pub fn get_record(conn: &Connection, collection: &str, id: &str) -> Result<Option<Record>> {
    let sql = format!(
        "SELECT id, data, created_at, updated_at FROM {} WHERE id = ?1",
        super::schema::data_table_ident(collection)
    );
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![id], |row| {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let created_at: String = row.get(2)?;
            let updated_at: String = row.get(3)?;
            let data: Value = serde_json::from_str(&data_str).unwrap_or(serde_json::json!({}));
            Ok(Record {
                id,
                data,
                created_at,
                updated_at,
            })
        })
        .map_err(|e| AppError::Internal(e.to_string()))?;
    match rows.next() {
        Some(Ok(r)) => Ok(Some(r)),
        Some(Err(e)) => Err(AppError::Internal(e.to_string())),
        None => Ok(None),
    }
}

pub fn list_records(
    conn: &Connection,
    collection: &str,
    page: i64,
    per_page: i64,
    search: &str,
) -> Result<RecordsPage> {
    let (where_clause, params_list) =
        if let Some((clause, words)) = search_clause(conn, collection, search)? {
            (format!(" WHERE {clause}"), words)
        } else {
            (String::new(), Vec::new())
        };

    let count_sql = format!(
        "SELECT COUNT(*) FROM {}{where_clause}",
        super::schema::data_table_ident(collection)
    );
    let total: i64 = if params_list.is_empty() {
        conn.query_row(&count_sql, [], |row| row.get(0))
            .map_err(|e| AppError::Internal(e.to_string()))?
    } else {
        let param_refs: Vec<&dyn rusqlite::types::ToSql> = params_list
            .iter()
            .map(|s| s as &dyn rusqlite::types::ToSql)
            .collect();
        conn.query_row(&count_sql, param_refs.as_slice(), |row| row.get(0))
            .map_err(|e| AppError::Internal(e.to_string()))?
    };

    let total_pages = std::cmp::max(1, (total + per_page - 1) / per_page);
    let offset = (page - 1) * per_page;

    let sql = format!(
        "SELECT id, data, created_at, updated_at FROM {}{where_clause} ORDER BY created_at DESC LIMIT ?{limit_idx} OFFSET ?{offset_idx}",
        super::schema::data_table_ident(collection),
        limit_idx = params_list.len() + 1,
        offset_idx = params_list.len() + 2,
    );
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut all_params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    for w in &params_list {
        all_params.push(Box::new(w.clone()));
    }
    all_params.push(Box::new(per_page));
    all_params.push(Box::new(offset));
    let param_refs: Vec<&dyn rusqlite::types::ToSql> =
        all_params.iter().map(|p| p.as_ref()).collect();

    let rows = stmt
        .query_map(param_refs.as_slice(), |row| {
            let id: String = row.get(0)?;
            let data_str: String = row.get(1)?;
            let created_at: String = row.get(2)?;
            let updated_at: String = row.get(3)?;
            let data: Value = serde_json::from_str(&data_str).unwrap_or(serde_json::json!({}));
            Ok(Record {
                id,
                data,
                created_at,
                updated_at,
            })
        })
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let mut records = Vec::new();
    for row in rows {
        records.push(row.map_err(|e| AppError::Internal(e.to_string()))?);
    }

    Ok(RecordsPage {
        records,
        total,
        page,
        per_page,
        total_pages,
    })
}

pub fn update_record(
    conn: &Connection,
    collection: &str,
    id: &str,
    data: &Value,
) -> Result<Record> {
    validate_record_document(data)?;
    let col = get_collection(conn, collection)?;
    let mut data = data.clone();
    if let Some(col) = &col
        && col.schema != "{}"
    {
        apply_schema_defaults(&mut data, &col.schema);
        validate_data(&data, &col.schema)?;
        validate_record_constraints(conn, collection, &col.schema, &data, Some(id))?;
    }
    let now = Utc::now().to_rfc3339();
    let raw = data.to_string();
    let sql = format!(
        "UPDATE {} SET data = ?1, updated_at = ?2 WHERE id = ?3",
        super::schema::data_table_ident(collection)
    );
    conn.execute(&sql, params![raw, now, id])
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if let Some(col) = &col
        && col.schema != "{}"
    {
        sync_schema_columns(conn, collection, id, &col.schema)?;
    }
    fts_upsert_record(conn, collection, id, &data)?;
    let existing = get_record(conn, collection, id)?;
    existing.ok_or_else(|| AppError::NotFound("record not found after update".into()))
}

pub fn delete_record(conn: &Connection, collection: &str, id: &str) -> Result<()> {
    let sql = format!(
        "DELETE FROM {} WHERE id = ?1",
        super::schema::data_table_ident(collection)
    );
    conn.execute(&sql, params![id])
        .map_err(|e| AppError::Internal(e.to_string()))?;
    fts_delete_record(conn, collection, id)?;
    Ok(())
}
