//! Persistent auth sessions and refresh-token rotation.

use chrono::Utc;
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::models::*;

pub const SESSION_TTL_SECS: i64 = 30 * 24 * 3600;

fn now() -> String {
    Utc::now().to_rfc3339()
}

fn token_hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

fn new_session_token(session_id: &str) -> String {
    let secret =
        Uuid::new_v4().to_string().replace('-', "") + &Uuid::new_v4().to_string().replace('-', "");
    format!("{session_id}_{secret}")
}

fn row_to_session(row: &rusqlite::Row) -> rusqlite::Result<AuthSession> {
    Ok(AuthSession {
        id: row.get(0)?,
        user_id: row.get(1)?,
        user_agent: row.get(2)?,
        ip: row.get(3)?,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
        last_used_at: row.get(6)?,
        expires_at: row.get(7)?,
        revoked_at: row.get(8)?,
    })
}

const COLS: &str =
    "id, user_id, user_agent, ip, created_at, updated_at, last_used_at, expires_at, revoked_at";

/// Creates a persistent session and returns `(session, refresh_token)`.
/// Only the SHA-256 hash of the refresh token is stored.
pub fn create_auth_session(
    conn: &Connection,
    user_id: &str,
    user_agent: &str,
    ip: &str,
) -> Result<(AuthSession, String)> {
    let id = Uuid::new_v4().to_string().replace('-', "");
    let token = new_session_token(&id);
    let expires_at = (Utc::now() + chrono::Duration::seconds(SESSION_TTL_SECS)).to_rfc3339();
    conn.execute(
        "INSERT INTO _auth_sessions (id, user_id, refresh_token_hash, user_agent, ip, expires_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, user_id, token_hash(&token), user_agent, ip, expires_at],
    )
    .map_err(|e| AppError::Internal(format!("create auth session: {e}")))?;
    let session = get_auth_session(conn, &id)?
        .ok_or_else(|| AppError::Internal("session missing after create".into()))?;
    Ok((session, token))
}

pub fn get_auth_session(conn: &Connection, id: &str) -> Result<Option<AuthSession>> {
    let mut stmt = conn
        .prepare(&format!("SELECT {COLS} FROM _auth_sessions WHERE id = ?1"))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![id], row_to_session)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    match rows.next() {
        Some(Ok(s)) => Ok(Some(s)),
        Some(Err(e)) => Err(AppError::Internal(e.to_string())),
        None => Ok(None),
    }
}

pub fn list_auth_sessions(conn: &Connection, user_id: &str) -> Result<Vec<AuthSession>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {COLS} FROM _auth_sessions WHERE user_id = ?1 ORDER BY created_at DESC"
        ))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let rows = stmt
        .query_map(params![user_id], row_to_session)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| AppError::Internal(e.to_string()))?);
    }
    Ok(out)
}

/// Rotates a refresh token. The atomic UPDATE includes the old hash, expiry
/// and non-revoked predicate, so a token cannot be reused even concurrently.
pub fn rotate_refresh_token(
    conn: &Connection,
    token: &str,
) -> Result<Option<(AuthSession, String)>> {
    let Some((session_id, _)) = token.split_once('_') else {
        return Ok(None);
    };
    let now = now();
    let new_token = new_session_token(session_id);
    let changed = conn
        .execute(
            "UPDATE _auth_sessions \
             SET refresh_token_hash = ?1, last_used_at = ?2, updated_at = ?2 \
             WHERE id = ?3 AND refresh_token_hash = ?4 AND revoked_at = '' AND expires_at > ?2",
            params![token_hash(&new_token), now, session_id, token_hash(token)],
        )
        .map_err(|e| AppError::Internal(format!("rotate refresh token: {e}")))?;
    if changed != 1 {
        return Ok(None);
    }
    let session = get_auth_session(conn, session_id)?
        .ok_or_else(|| AppError::Internal("session missing after rotation".into()))?;
    Ok(Some((session, new_token)))
}

/// Revokes the session matching a refresh token. Returns whether a live
/// session was found and revoked.
pub fn revoke_refresh_token(conn: &Connection, token: &str) -> Result<bool> {
    let changed = conn
        .execute(
            "UPDATE _auth_sessions SET revoked_at = ?1, updated_at = ?1 \
             WHERE refresh_token_hash = ?2 AND revoked_at = ''",
            params![now(), token_hash(token)],
        )
        .map_err(|e| AppError::Internal(format!("revoke refresh token: {e}")))?;
    Ok(changed == 1)
}

/// Revokes one session by id. `user_id` scopes the mutation to the owner;
/// pass an empty string only after checking admin authorization.
pub fn revoke_auth_session(conn: &Connection, id: &str, user_id: &str) -> Result<bool> {
    let changed = if user_id.is_empty() {
        conn.execute(
            "UPDATE _auth_sessions SET revoked_at = ?1, updated_at = ?1 WHERE id = ?2 AND revoked_at = ''",
            params![now(), id],
        )
    } else {
        conn.execute(
            "UPDATE _auth_sessions SET revoked_at = ?1, updated_at = ?1 WHERE id = ?2 AND user_id = ?3 AND revoked_at = ''",
            params![now(), id, user_id],
        )
    }
    .map_err(|e| AppError::Internal(format!("revoke auth session: {e}")))?;
    Ok(changed == 1)
}

/// Whether a session id exists, is unexpired, and has not been revoked.
pub fn auth_session_active(conn: &Connection, id: &str) -> Result<bool> {
    let Some(session) = get_auth_session(conn, id)? else {
        return Ok(false);
    };
    Ok(session.revoked_at.is_empty() && session.expires_at > now())
}
