//! Resumable chunked upload sessions. Chunks may be raw binary or a multipart
//! `file` field; clients resume with the server-reported `upload-offset`.

use axum::extract::Request;
use axum::response::Response;

use super::*;

/// Serializes chunk appends so concurrent retries cannot both pass the same
/// offset check and corrupt the temporary object. Upload throughput is still
/// bounded by chunk size; completion/listing are unaffected.
static UPLOAD_APPEND_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn clean_path(path: &str) -> String {
    let mut p = if path.trim().is_empty() {
        "/"
    } else {
        path.trim()
    }
    .to_string();
    if !p.starts_with('/') {
        p.insert(0, '/');
    }
    if !p.ends_with('/') {
        p.push('/');
    }
    if p.contains("..") { "/".into() } else { p }
}

fn upload_temp_path(state: &AppState, id: &str) -> std::path::PathBuf {
    state.storage_dir.join("uploads").join(id)
}

async fn load_owned_upload(
    state: &AppState,
    bucket: &str,
    id: &str,
    user_id: &str,
) -> std::result::Result<UploadSession, AppError> {
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let upload = db::get_upload_session(&conn, id)?
        .ok_or_else(|| AppError::NotFound("upload not found".into()))?;
    if upload.bucket != bucket || upload.user_id != user_id {
        return Err(AppError::NotFound("upload not found".into()));
    }
    Ok(upload)
}

/// POST /api/buckets/{bucket}/uploads — create a resumable upload session.
pub async fn create_upload_session(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(bucket): Path<String>,
    Json(mut req): Json<CreateUploadRequest>,
) -> std::result::Result<(StatusCode, Json<UploadSession>), AppError> {
    let claims = extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    if db::get_bucket(&conn, &bucket)?.is_none() {
        return Err(AppError::NotFound("bucket not found".into()));
    }
    req.path = clean_path(&req.path);
    let id = uuid::Uuid::new_v4().to_string().replace('-', "");
    let upload = db::create_upload_session(&conn, &id, &claims.user_id, &bucket, &req)?;
    let dir = state.storage_dir.join("uploads");
    std::fs::create_dir_all(&dir)
        .map_err(|e| AppError::Internal(format!("create upload dir: {e}")))?;
    std::fs::write(upload_temp_path(&state, &id), b"")
        .map_err(|e| AppError::Internal(format!("create upload temp file: {e}")))?;
    Ok((StatusCode::CREATED, Json(upload)))
}

pub async fn get_upload_session(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((bucket, id)): Path<(String, String)>,
) -> std::result::Result<Json<UploadSession>, AppError> {
    let claims = extract_claims(&headers)?;
    Ok(Json(
        load_owned_upload(&state, &bucket, &id, &claims.user_id).await?,
    ))
}

pub async fn head_upload_session(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((bucket, id)): Path<(String, String)>,
) -> std::result::Result<Response<Body>, AppError> {
    let claims = extract_claims(&headers)?;
    let upload = load_owned_upload(&state, &bucket, &id, &claims.user_id).await?;
    Response::builder()
        .status(StatusCode::OK)
        .header("upload-offset", upload.offset.to_string())
        .header("upload-length", upload.total_size.to_string())
        .header("x-openbase-upload-status", &upload.status)
        .body(Body::empty())
        .map_err(|e| AppError::Internal(e.to_string()))
}

async fn chunk_bytes(req: Request, content_type: &str) -> std::result::Result<Vec<u8>, AppError> {
    if content_type.starts_with("multipart/form-data") {
        let boundary = multer::parse_boundary(content_type)
            .map_err(|_| AppError::BadRequest("could not parse multipart boundary".into()))?;
        let stream = http_body_util::BodyDataStream::new(req.into_body());
        let mut multipart = multer::Multipart::new(stream, boundary);
        while let Some(field) = multipart
            .next_field()
            .await
            .map_err(|e| AppError::BadRequest(format!("multipart error: {e}")))?
        {
            if field.name() == Some("file") || field.file_name().is_some() {
                return Ok(field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("read chunk: {e}")))?
                    .to_vec());
            }
        }
        return Err(AppError::BadRequest("no chunk file field".into()));
    }
    axum::body::to_bytes(req.into_body(), 10 * 1024 * 1024 + 1)
        .await
        .map(|b| b.to_vec())
        .map_err(|e| AppError::BadRequest(format!("read chunk: {e}")))
}

/// PATCH /api/buckets/{bucket}/uploads/{id} — append the next chunk. The
/// `upload-offset` header makes retries idempotency-safe: mismatches are 409.
pub async fn append_upload_chunk(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((bucket, id)): Path<(String, String)>,
    req: Request,
) -> std::result::Result<Json<UploadSession>, AppError> {
    let claims = extract_claims(&headers)?;
    let _append_guard = UPLOAD_APPEND_LOCK.lock().await;
    let upload = load_owned_upload(&state, &bucket, &id, &claims.user_id).await?;
    if upload.status != "uploading" {
        return Err(AppError::Conflict("upload is already complete".into()));
    }
    let offset = headers
        .get("upload-offset")
        .or_else(|| headers.get("x-upload-offset"))
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<i64>().ok())
        .ok_or_else(|| AppError::BadRequest("upload-offset header required".into()))?;
    if offset != upload.offset {
        return Err(AppError::Conflict(format!(
            "upload offset mismatch: server is at {}",
            upload.offset
        )));
    }
    let content_type = headers
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let bytes = chunk_bytes(req, &content_type).await?;
    if bytes.is_empty() {
        return Err(AppError::BadRequest("empty upload chunk".into()));
    }
    let new_offset = upload.offset + bytes.len() as i64;
    if upload.total_size > 0 && new_offset > upload.total_size {
        return Err(AppError::BadRequest(
            "chunk exceeds declared upload length".into(),
        ));
    }
    let temp = upload_temp_path(&state, &id);
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&temp)
        .map_err(|e| AppError::Internal(format!("open upload: {e}")))?;
    use std::io::Write;
    file.write_all(&bytes)
        .map_err(|e| AppError::Internal(format!("write upload chunk: {e}")))?;

    let complete_header = headers
        .get("x-upload-complete")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v == "true" || v == "1");
    let complete = complete_header || (upload.total_size > 0 && new_offset == upload.total_size);
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    db::update_upload_offset(&conn, &id, new_offset)?;
    if complete {
        let file_id = uuid::Uuid::new_v4().to_string().replace('-', "");
        let dir = state.storage_dir.join("storage").join(&bucket);
        std::fs::create_dir_all(&dir)
            .map_err(|e| AppError::Internal(format!("create storage dir: {e}")))?;
        std::fs::rename(&temp, dir.join(&file_id))
            .map_err(|e| AppError::Internal(format!("finish upload: {e}")))?;
        db::insert_file_with_meta(
            &conn,
            &bucket,
            &file_id,
            &upload.filename,
            &upload.mime_type,
            new_offset,
            &upload.path,
            &upload.metadata,
        )?;
        db::complete_upload_session(&conn, &id, &file_id)?;
    }
    let updated = db::get_upload_session(&conn, &id)?
        .ok_or_else(|| AppError::Internal("upload missing after append".into()))?;
    Ok(Json(updated))
}

/// DELETE /api/buckets/{bucket}/uploads/{id} — abandon an incomplete upload.
pub async fn delete_upload_session(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((bucket, id)): Path<(String, String)>,
) -> std::result::Result<StatusCode, AppError> {
    let claims = extract_claims(&headers)?;
    let upload = load_owned_upload(&state, &bucket, &id, &claims.user_id).await?;
    if upload.status != "complete" {
        let _ = std::fs::remove_file(upload_temp_path(&state, &id));
    }
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    conn.execute(
        "DELETE FROM _upload_sessions WHERE id = ?1",
        rusqlite::params![id],
    )
    .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(StatusCode::NO_CONTENT)
}
