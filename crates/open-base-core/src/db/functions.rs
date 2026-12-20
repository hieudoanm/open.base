use chrono::Utc;
use rusqlite::{Connection, params};

use crate::models::*;

const FN_COLS: &str = "name, code, invocation_policy, timeout_ms, allow_fetch, allow_write, allow_secrets, fetch_hosts, created_at, updated_at";

fn row_to_function(row: &rusqlite::Row) -> rusqlite::Result<Function> {
    Ok(Function {
        name: row.get(0)?,
        code: row.get(1)?,
        invocation_policy: row.get(2)?,
        timeout_ms: row.get(3)?,
        allow_fetch: row.get::<_, i64>(4)? != 0,
        allow_write: row.get::<_, i64>(5)? != 0,
        allow_secrets: row.get::<_, i64>(6)? != 0,
        fetch_hosts: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

/// Creates or replaces a function by name.
pub fn upsert_function(conn: &Connection, req: &UpsertFunctionRequest) -> Result<Function> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO _functions (name, code, invocation_policy, timeout_ms, allow_fetch, allow_write, allow_secrets, fetch_hosts, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)
         ON CONFLICT(name) DO UPDATE SET code = ?2, invocation_policy = ?3, timeout_ms = ?4,
           allow_fetch = ?5, allow_write = ?6, allow_secrets = ?7, fetch_hosts = ?8, updated_at = ?9",
        params![
            req.name,
            req.code,
            req.invocation_policy,
            req.timeout_ms.clamp(1, 30_000),
            req.allow_fetch as i64,
            req.allow_write as i64,
            req.allow_secrets as i64,
            req.fetch_hosts,
            now
        ],
    )
    .map_err(|e| AppError::Internal(format!("upsert function: {e}")))?;
    get_function(conn, &req.name)?
        .ok_or_else(|| AppError::Internal("function not found after upsert".into()))
}

pub fn get_function(conn: &Connection, name: &str) -> Result<Option<Function>> {
    let mut stmt = conn
        .prepare(&format!("SELECT {FN_COLS} FROM _functions WHERE name = ?1"))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![name], row_to_function)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    match rows.next() {
        Some(Ok(f)) => Ok(Some(f)),
        Some(Err(e)) => Err(AppError::Internal(e.to_string())),
        None => Ok(None),
    }
}

pub fn list_functions(conn: &Connection) -> Result<Vec<Function>> {
    let mut stmt = conn
        .prepare(&format!("SELECT {FN_COLS} FROM _functions ORDER BY name"))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let rows = stmt
        .query_map([], row_to_function)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rows.collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub fn delete_function(conn: &Connection, name: &str) -> Result<bool> {
    let n = conn
        .execute("DELETE FROM _functions WHERE name = ?1", params![name])
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(n > 0)
}

#[allow(clippy::too_many_arguments)]
pub fn insert_function_log(
    conn: &Connection,
    id: &str,
    function_name: &str,
    status: &str,
    input: &str,
    result: &str,
    error: &str,
    duration_ms: i64,
    user_id: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO _function_logs (id, function_name, status, input, result, error, duration_ms, user_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![id, function_name, status, input, result, error, duration_ms, user_id, Utc::now().to_rfc3339()],
    )
    .map_err(|e| AppError::Internal(format!("insert function log: {e}")))?;
    Ok(())
}

pub fn list_function_logs(
    conn: &Connection,
    function_name: &str,
    limit: i64,
) -> Result<Vec<FunctionLog>> {
    let mut stmt = conn
        .prepare("SELECT id, function_name, status, input, result, error, duration_ms, user_id, created_at FROM _function_logs WHERE function_name = ?1 ORDER BY created_at DESC LIMIT ?2")
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let rows = stmt
        .query_map(params![function_name, limit.clamp(1, 500)], |row| {
            Ok(FunctionLog {
                id: row.get(0)?,
                function_name: row.get(1)?,
                status: row.get(2)?,
                input: row.get(3)?,
                result: row.get(4)?,
                error: row.get(5)?,
                duration_ms: row.get(6)?,
                user_id: row.get(7)?,
                created_at: row.get(8)?,
            })
        })
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| AppError::Internal(e.to_string()))?);
    }
    Ok(out)
}

pub fn update_function_log(
    conn: &Connection,
    id: &str,
    status: &str,
    result: &str,
    error: &str,
    duration_ms: i64,
) -> Result<()> {
    conn.execute(
        "UPDATE _function_logs SET status = ?2, result = ?3, error = ?4, duration_ms = ?5 WHERE id = ?1",
        params![id, status, result, error, duration_ms],
    )
    .map_err(|e| AppError::Internal(format!("update function log: {e}")))?;
    Ok(())
}

pub fn get_function_log(conn: &Connection, id: &str) -> Result<Option<FunctionLog>> {
    let mut stmt = conn
        .prepare("SELECT id, function_name, status, input, result, error, duration_ms, user_id, created_at FROM _function_logs WHERE id = ?1")
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![id], |row| {
            Ok(FunctionLog {
                id: row.get(0)?,
                function_name: row.get(1)?,
                status: row.get(2)?,
                input: row.get(3)?,
                result: row.get(4)?,
                error: row.get(5)?,
                duration_ms: row.get(6)?,
                user_id: row.get(7)?,
                created_at: row.get(8)?,
            })
        })
        .map_err(|e| AppError::Internal(e.to_string()))?;
    match rows.next() {
        Some(Ok(v)) => Ok(Some(v)),
        Some(Err(e)) => Err(AppError::Internal(e.to_string())),
        None => Ok(None),
    }
}
