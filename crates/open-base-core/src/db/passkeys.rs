//! Passkey credential and single-use challenge persistence. Credential JSON is
//! opaque to core; cryptographic verification lives in `open-base-server`.

use chrono::Utc;
use rusqlite::{Connection, params};

use crate::models::*;

pub fn insert_passkey(
    conn: &Connection,
    id: &str,
    user_id: &str,
    name: &str,
    credential_id: &str,
    credential: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO _passkeys (id, user_id, name, credential_id, credential, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
        params![id, user_id, name, credential_id, credential, Utc::now().to_rfc3339()],
    )
    .map_err(|e| {
        if e.to_string().contains("UNIQUE") {
            AppError::Conflict("passkey credential is already registered".into())
        } else {
            AppError::Internal(format!("insert passkey: {e}"))
        }
    })?;
    Ok(())
}

fn row_to_passkey(row: &rusqlite::Row) -> rusqlite::Result<PasskeyRecord> {
    Ok(PasskeyRecord {
        id: row.get(0)?,
        user_id: row.get(1)?,
        name: row.get(2)?,
        credential_id: row.get(3)?,
        credential: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
        last_used_at: row.get::<_, Option<String>>(7)?.unwrap_or_default(),
    })
}

const COLS: &str =
    "id, user_id, name, credential_id, credential, created_at, updated_at, last_used_at";

pub fn list_passkeys(conn: &Connection, user_id: &str) -> Result<Vec<PasskeyRecord>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {COLS} FROM _passkeys WHERE user_id = ?1 ORDER BY created_at"
        ))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let rows = stmt
        .query_map(params![user_id], row_to_passkey)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rows.collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub fn list_all_passkeys(conn: &Connection) -> Result<Vec<PasskeyRecord>> {
    let mut stmt = conn
        .prepare(&format!("SELECT {COLS} FROM _passkeys ORDER BY created_at"))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let rows = stmt
        .query_map([], row_to_passkey)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rows.collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub fn get_passkey_by_credential_id(
    conn: &Connection,
    credential_id: &str,
) -> Result<Option<PasskeyRecord>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {COLS} FROM _passkeys WHERE credential_id = ?1"
        ))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![credential_id], row_to_passkey)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    match rows.next() {
        Some(Ok(v)) => Ok(Some(v)),
        Some(Err(e)) => Err(AppError::Internal(e.to_string())),
        None => Ok(None),
    }
}

pub fn update_passkey_credential(conn: &Connection, id: &str, credential: &str) -> Result<()> {
    conn.execute(
        "UPDATE _passkeys SET credential = ?2, last_used_at = ?3, updated_at = ?3 WHERE id = ?1",
        params![id, credential, Utc::now().to_rfc3339()],
    )
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}

pub fn delete_passkey(conn: &Connection, id: &str, user_id: &str) -> Result<bool> {
    let n = conn
        .execute(
            "DELETE FROM _passkeys WHERE id = ?1 AND user_id = ?2",
            params![id, user_id],
        )
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(n > 0)
}

pub fn store_passkey_challenge(
    conn: &Connection,
    id: &str,
    user_id: &str,
    kind: &str,
    state: &str,
) -> Result<()> {
    let expires = (Utc::now() + chrono::Duration::minutes(5)).to_rfc3339();
    conn.execute(
        "INSERT INTO _passkey_challenges (id, user_id, kind, state, expires_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, user_id, kind, state, expires, Utc::now().to_rfc3339()],
    )
    .map_err(|e| AppError::Internal(format!("store passkey challenge: {e}")))?;
    Ok(())
}

/// Atomically consumes a challenge row so it cannot be replayed, even if
/// cryptographic verification subsequently fails. The single `DELETE ...
/// RETURNING` statement avoids a select-then-delete race between concurrent
/// finish requests.
pub fn take_passkey_challenge(
    conn: &Connection,
    id: &str,
    kind: &str,
) -> Result<Option<(String, String)>> {
    let now = Utc::now().to_rfc3339();
    match conn.query_row(
        "DELETE FROM _passkey_challenges          WHERE id = ?1 AND kind = ?2 AND expires_at > ?3          RETURNING user_id, state",
        params![id, kind, now],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    ) {
        Ok(row) => Ok(Some(row)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(AppError::Internal(format!("take passkey challenge: {e}"))),
    }
}
