//! Resumable upload-session metadata. Bytes live under `uploads/` in the
//! server data directory until completion.

use chrono::Utc;
use rusqlite::{Connection, params};

use crate::models::*;

const COLS: &str = "id, user_id, bucket, filename, mime_type, total_size, offset, path, metadata, status, file_id, created_at, updated_at";

fn row_to_upload(row: &rusqlite::Row) -> rusqlite::Result<UploadSession> {
    let metadata_raw: String = row.get(8)?;
    Ok(UploadSession {
        id: row.get(0)?,
        user_id: row.get(1)?,
        bucket: row.get(2)?,
        filename: row.get(3)?,
        mime_type: row.get(4)?,
        total_size: row.get(5)?,
        offset: row.get(6)?,
        path: row.get(7)?,
        metadata: serde_json::from_str(&metadata_raw).unwrap_or_else(|_| serde_json::json!({})),
        status: row.get(9)?,
        file_id: row.get(10)?,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
    })
}

pub fn create_upload_session(
    conn: &Connection,
    id: &str,
    user_id: &str,
    bucket: &str,
    req: &CreateUploadRequest,
) -> Result<UploadSession> {
    if req.filename.trim().is_empty()
        || req.filename.contains(['/', '\\'])
        || req.filename.contains("..")
    {
        return Err(AppError::BadRequest("valid filename is required".into()));
    }
    let now = Utc::now().to_rfc3339();
    let mime = if req.mime_type.is_empty() {
        "application/octet-stream"
    } else {
        &req.mime_type
    };
    conn.execute(
        "INSERT INTO _upload_sessions (id, user_id, bucket, filename, mime_type, total_size, offset, path, metadata, status, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8, 'uploading', ?9, ?9)",
        params![id, user_id, bucket, req.filename, mime, req.total_size.max(0), req.path, req.metadata.to_string(), now],
    )
    .map_err(|e| AppError::Internal(format!("create upload session: {e}")))?;
    get_upload_session(conn, id)?.ok_or_else(|| AppError::Internal("upload session missing".into()))
}

pub fn get_upload_session(conn: &Connection, id: &str) -> Result<Option<UploadSession>> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {COLS} FROM _upload_sessions WHERE id = ?1"
        ))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut rows = stmt
        .query_map(params![id], row_to_upload)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    match rows.next() {
        Some(Ok(v)) => Ok(Some(v)),
        Some(Err(e)) => Err(AppError::Internal(e.to_string())),
        None => Ok(None),
    }
}

pub fn update_upload_offset(conn: &Connection, id: &str, offset: i64) -> Result<()> {
    conn.execute(
        "UPDATE _upload_sessions SET offset = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, offset, Utc::now().to_rfc3339()],
    )
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}

pub fn complete_upload_session(conn: &Connection, id: &str, file_id: &str) -> Result<()> {
    conn.execute(
        "UPDATE _upload_sessions SET status = 'complete', file_id = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, file_id, Utc::now().to_rfc3339()],
    )
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(())
}
