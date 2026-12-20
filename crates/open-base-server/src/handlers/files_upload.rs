//! Multipart file upload handler.

use super::*;

pub async fn upload_file(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(bucket): Path<String>,
    req: axum::extract::Request,
) -> std::result::Result<(StatusCode, Json<FileRecord>), AppError> {
    extract_claims(&headers)?;

    let content_type = headers
        .get(axum::http::header::CONTENT_TYPE)
        .ok_or_else(|| AppError::BadRequest("content-type header required".into()))?
        .to_str()
        .map_err(|_| AppError::BadRequest("invalid content-type".into()))?
        .to_string();

    let boundary = multer::parse_boundary(&content_type)
        .map_err(|_| AppError::BadRequest("could not parse multipart boundary".into()))?;

    {
        let conn = state
            .db
            .get()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let existing = db::get_bucket(&conn, &bucket)?;
        if existing.is_none() {
            return Err(AppError::NotFound("bucket not found".into()));
        }
    }

    let stream = http_body_util::BodyDataStream::new(req.into_body());
    let mut multipart = multer::Multipart::new(stream, boundary);

    let mut file_name = "file".to_string();
    let mut mime_type = "application/octet-stream".to_string();
    let mut data = Vec::new();
    let mut path = "/".to_string();
    let mut metadata = serde_json::json!({});
    let mut saw_file = false;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("multipart error: {e}")))?
    {
        let field_name = field.name().unwrap_or("").to_string();
        if field_name == "path" {
            path = field.text().await.unwrap_or_else(|_| "/".into());
            continue;
        }
        if field_name == "metadata" {
            if let Ok(text) = field.text().await
                && let Ok(value) = serde_json::from_str::<serde_json::Value>(&text)
            {
                metadata = value;
            }
            continue;
        }
        if !saw_file && (field_name == "file" || field.file_name().is_some()) {
            saw_file = true;
            file_name = field.file_name().unwrap_or("file").to_string();
            mime_type = field
                .content_type()
                .map(|m| m.to_string())
                .unwrap_or_else(|| "application/octet-stream".to_string());
            data = field
                .bytes()
                .await
                .map_err(|e| AppError::BadRequest(format!("read file error: {e}")))?
                .to_vec();
        }
    }
    if !saw_file {
        return Err(AppError::BadRequest("no file field in multipart".into()));
    }

    if data.len() > 10 * 1024 * 1024 {
        return Err(AppError::BadRequest("file too large, max 10MB".into()));
    }

    if data.is_empty() {
        return Err(AppError::BadRequest("file is empty".into()));
    }

    if mime_type == "application/octet-stream"
        && let Some(t) = infer::get(&data)
    {
        mime_type = t.mime_type().to_string();
    }

    let id = uuid::Uuid::new_v4().to_string().replace('-', "");
    let file_dir = state.storage_dir.join("storage").join(&bucket);
    std::fs::create_dir_all(&file_dir)
        .map_err(|e| AppError::Internal(format!("create storage dir: {e}")))?;
    let file_path = file_dir.join(&id);
    tokio::fs::write(&file_path, &data)
        .await
        .map_err(|e| AppError::Internal(format!("write file: {e}")))?;

    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let record = db::insert_file_with_meta(
        &conn,
        &bucket,
        &id,
        &file_name,
        &mime_type,
        data.len() as i64,
        &path,
        &metadata,
    )?;
    Ok((StatusCode::CREATED, Json(record)))
}
