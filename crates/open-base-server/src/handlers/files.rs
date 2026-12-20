use super::*;

pub async fn list_files(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(bucket): Path<String>,
    Query(params): Query<PaginationParams>,
) -> std::result::Result<Json<FilesPage>, AppError> {
    extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let existing = db::get_bucket(&conn, &bucket)?;
    if existing.is_none() {
        return Err(AppError::NotFound("bucket not found".into()));
    }
    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
    let files = db::list_files_filtered(
        &conn,
        &bucket,
        page,
        per_page,
        params.path.as_deref().unwrap_or(""),
    )?;
    Ok(Json(files))
}

fn parse_range(
    header: Option<&str>,
    len: usize,
) -> std::result::Result<Option<(usize, usize)>, AppError> {
    let Some(header) = header else {
        return Ok(None);
    };
    let Some(spec) = header.strip_prefix("bytes=") else {
        return Ok(None);
    };
    let Some((start_raw, end_raw)) = spec.split_once('-') else {
        return Err(AppError::BadRequest("invalid range".into()));
    };
    if len == 0 {
        return Err(AppError::BadRequest("invalid range".into()));
    }
    let (start, end) = if start_raw.is_empty() {
        let suffix: usize = end_raw
            .parse()
            .map_err(|_| AppError::BadRequest("invalid range".into()))?;
        if suffix == 0 {
            return Err(AppError::BadRequest("invalid range".into()));
        }
        (len.saturating_sub(suffix), len - 1)
    } else {
        let start: usize = start_raw
            .parse()
            .map_err(|_| AppError::BadRequest("invalid range".into()))?;
        let end = if end_raw.is_empty() {
            len - 1
        } else {
            end_raw
                .parse()
                .map_err(|_| AppError::BadRequest("invalid range".into()))?
        };
        (start, end.min(len - 1))
    };
    if start >= len || start > end {
        return Err(AppError::BadRequest("unsatisfiable range".into()));
    }
    Ok(Some((start, end)))
}

fn file_response(
    file: &FileRecord,
    bytes: Vec<u8>,
    range_header: Option<&str>,
) -> std::result::Result<axum::response::Response<Body>, AppError> {
    let total_len = bytes.len();
    let (status, body, content_range) = match parse_range(range_header, total_len)? {
        Some((start, end)) => (
            StatusCode::PARTIAL_CONTENT,
            bytes[start..=end].to_vec(),
            format!("bytes {start}-{end}/{total_len}"),
        ),
        None => (StatusCode::OK, bytes, String::new()),
    };
    let mut response = axum::response::Response::builder()
        .status(status)
        .header(axum::http::header::CONTENT_TYPE, &file.mime_type)
        .header(
            axum::http::header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", file.filename),
        )
        .header(axum::http::header::ACCEPT_RANGES, "bytes")
        .header(axum::http::header::CONTENT_LENGTH, body.len().to_string())
        .header("x-openbase-path", &file.path);
    if !content_range.is_empty() {
        response = response.header(axum::http::header::CONTENT_RANGE, content_range);
    }
    response
        .body(Body::from(body))
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn download_file(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((bucket, file_id)): Path<(String, String)>,
    Query(q): Query<FileAccessQuery>,
) -> std::result::Result<axum::response::Response<Body>, AppError> {
    if !file_access_allowed(&state, &headers, &bucket, &file_id, q.token.as_deref()).await? {
        return Err(AppError::Unauthorized("authentication required".into()));
    }

    let f = {
        let conn = state
            .db
            .get()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let f =
            db::get_file(&conn, &file_id)?.ok_or_else(|| AppError::NotFound("not found".into()))?;
        if f.bucket != bucket {
            return Err(AppError::NotFound("not found".into()));
        }
        f
    };

    let file_path = state
        .storage_dir
        .join("storage")
        .join(&bucket)
        .join(&file_id);
    let wants_resize =
        (q.width.is_some() || q.height.is_some()) && crate::image::is_supported_image(&f.mime_type);
    let data = if wants_resize {
        crate::image::resize_image(&file_path, q.width, q.height).map_err(AppError::Internal)?
    } else {
        tokio::fs::read(&file_path)
            .await
            .map_err(|_| AppError::NotFound("file not found on disk".into()))?
    };
    let mut f = f;
    if wants_resize {
        f.mime_type = "image/jpeg".into();
    }
    let range = if wants_resize {
        None
    } else {
        headers
            .get(axum::http::header::RANGE)
            .and_then(|v| v.to_str().ok())
    };
    file_response(&f, data, range)
}

/// HEAD /api/buckets/{bucket}/files/{file_id} — metadata and byte length
/// without downloading the object.
pub async fn head_file(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((bucket, file_id)): Path<(String, String)>,
    Query(q): Query<FileAccessQuery>,
) -> std::result::Result<axum::response::Response<Body>, AppError> {
    if !file_access_allowed(&state, &headers, &bucket, &file_id, q.token.as_deref()).await? {
        return Err(AppError::Unauthorized("authentication required".into()));
    }
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let f = db::get_file(&conn, &file_id)?.ok_or_else(|| AppError::NotFound("not found".into()))?;
    if f.bucket != bucket {
        return Err(AppError::NotFound("not found".into()));
    }
    axum::response::Response::builder()
        .status(StatusCode::OK)
        .header(axum::http::header::CONTENT_TYPE, &f.mime_type)
        .header(axum::http::header::CONTENT_LENGTH, f.size.to_string())
        .header(axum::http::header::ACCEPT_RANGES, "bytes")
        .header("x-openbase-path", &f.path)
        .header("x-openbase-metadata", f.metadata.to_string())
        .body(Body::empty())
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn delete_file(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((bucket, file_id)): Path<(String, String)>,
) -> std::result::Result<StatusCode, AppError> {
    extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let f = db::get_file(&conn, &file_id)?;
    match f {
        Some(ref f) if f.bucket == bucket => {}
        _ => return Err(AppError::NotFound("not found".into())),
    }
    let deleted = db::delete_file(&conn, &file_id)?;
    if deleted.is_some() {
        let file_path = state
            .storage_dir
            .join("storage")
            .join(&bucket)
            .join(&file_id);
        let _ = std::fs::remove_file(&file_path);
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_thumbnail(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((bucket, file_id)): Path<(String, String)>,
    Query(q): Query<FileAccessQuery>,
) -> std::result::Result<axum::response::Response<Body>, AppError> {
    if !file_access_allowed(&state, &headers, &bucket, &file_id, q.token.as_deref()).await? {
        return Err(AppError::Unauthorized("authentication required".into()));
    }
    let f = {
        let conn = state
            .db
            .get()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let f =
            db::get_file(&conn, &file_id)?.ok_or_else(|| AppError::NotFound("not found".into()))?;
        if f.bucket != bucket {
            return Err(AppError::NotFound("not found".into()));
        }
        f
    };
    if !crate::image::is_supported_image(&f.mime_type) {
        return Err(AppError::BadRequest("unsupported image type".into()));
    }
    let file_path = state
        .storage_dir
        .join("storage")
        .join(&bucket)
        .join(&file_id);
    let thumb_data =
        crate::image::resize_image(&file_path, q.width.or(Some(256)), q.height.or(Some(256)))
            .map_err(AppError::Internal)?;
    let response = axum::response::Response::builder()
        .header(axum::http::header::CONTENT_TYPE, "image/jpeg")
        .body(Body::from(thumb_data))
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(response)
}
