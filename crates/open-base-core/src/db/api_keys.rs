//! Scoped API keys for machine clients.

use chrono::Utc;
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

use crate::models::*;

pub fn hash_api_key(plaintext: &str) -> String {
    hex::encode(Sha256::digest(plaintext.as_bytes()))
}

fn row_to_key(row: &rusqlite::Row) -> rusqlite::Result<ApiKey> {
    let scopes_raw: String = row.get(4)?;
    Ok(ApiKey {
        id: row.get(0)?,
        user_id: row.get(1)?,
        name: row.get(2)?,
        prefix: row.get(3)?,
        scopes: serde_json::from_str(&scopes_raw).unwrap_or_default(),
        expires_at: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
        revoked_at: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
        last_used_at: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
        created_at: row.get(8)?,
    })
}

const COLS: &str =
    "id, user_id, name, prefix, scopes, expires_at, revoked_at, last_used_at, created_at";

/// Creates an API key and returns `(metadata, plaintext)`. Plaintext is a
/// 64-hex-character random credential prefixed with `obk_`.
pub fn create_api_key(
    conn: &Connection,
    user_id: &str,
    name: &str,
    scopes: &[String],
    expires_in_days: Option<i64>,
) -> Result<(ApiKey, String)> {
    if name.trim().is_empty() {
        return Err(AppError::BadRequest("api key name is required".into()));
    }
    let id = uuid::Uuid::new_v4().to_string().replace('-', "");
    let secret = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let plaintext = format!("obk_{secret}");
    let prefix = plaintext.chars().take(12).collect::<String>();
    let expires_at = expires_in_days
        .filter(|days| *days > 0)
        .map(|days| (Utc::now() + chrono::Duration::days(days)).to_rfc3339())
        .unwrap_or_default();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO _api_keys (id, user_id, name, prefix, key_hash, scopes, expires_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, NULLIF(?7, ''), ?8)",
        params![
            id,
            user_id,
            name,
            prefix,
            hash_api_key(&plaintext),
            serde_json::to_string(scopes).unwrap_or_else(|_| "[]".into()),
            expires_at,
            now
        ],
    )
    .map_err(|e| AppError::Internal(format!("create api key: {e}")))?;
    let key =
        get_api_key(conn, &id)?.ok_or_else(|| AppError::Internal("api key missing".into()))?;
    Ok((key, plaintext))
}

pub fn get_api_key(conn: &Connection, id: &str) -> Result<Option<ApiKey>> {
    let mut stmt = conn
        .prepare(&format!("SELECT {COLS} FROM _api_keys WHERE id = ?1"))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![id], row_to_key)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    match rows.next() {
        Some(Ok(k)) => Ok(Some(k)),
        Some(Err(e)) => Err(AppError::Internal(e.to_string())),
        None => Ok(None),
    }
}

pub fn list_api_keys(conn: &Connection, user_id: &str) -> Result<Vec<ApiKey>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {COLS} FROM _api_keys WHERE user_id = ?1 ORDER BY created_at DESC"
        ))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let rows = stmt
        .query_map(params![user_id], row_to_key)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| AppError::Internal(e.to_string()))?);
    }
    Ok(out)
}

/// Validates a plaintext key, enforcing revocation/expiry and recording use.
pub fn validate_api_key(conn: &Connection, plaintext: &str) -> Result<Option<ApiKey>> {
    let hash = hash_api_key(plaintext);
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {COLS} FROM _api_keys WHERE key_hash = ?1 AND revoked_at IS NULL AND (expires_at IS NULL OR expires_at > ?2)"
        ))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let now = Utc::now().to_rfc3339();
    let mut rows = stmt
        .query_map(params![hash, now], row_to_key)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let key = match rows.next() {
        Some(Ok(k)) => k,
        Some(Err(e)) => return Err(AppError::Internal(e.to_string())),
        None => return Ok(None),
    };
    conn.execute(
        "UPDATE _api_keys SET last_used_at = ?1 WHERE id = ?2",
        params![Utc::now().to_rfc3339(), key.id],
    )
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Some(key))
}

pub fn revoke_api_key(conn: &Connection, id: &str, user_id: &str) -> Result<bool> {
    let n = conn
        .execute(
            "UPDATE _api_keys SET revoked_at = ?1 WHERE id = ?2 AND user_id = ?3 AND revoked_at IS NULL",
            params![Utc::now().to_rfc3339(), id, user_id],
        )
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(n > 0)
}
