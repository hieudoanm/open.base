use super::*;

async fn bytes_request(
    app: &Router,
    method: &str,
    path: &str,
    token: &str,
    content_type: &str,
    bytes: &[u8],
    extra: &[(&str, &str)],
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("Content-Type", content_type)
        .header("Authorization", format!("Bearer {token}"));
    for (name, value) in extra {
        builder = builder.header(*name, *value);
    }
    let req = builder.body(Body::from(bytes.to_vec())).unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let body_bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let value = serde_json::from_slice(&body_bytes).unwrap_or(Value::Null);
    (status, headers, value)
}

#[tokio::test]
async fn test_resumable_upload_path_metadata_range_and_head() {
    let (app, state) = test_app_with_state().await;
    let token = register_admin(&app, &state).await;
    let body = serde_json::json!({"name": "assets", "is_public": false});
    let (status, _) = request(&app, "POST", "/api/buckets", Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);

    let body = serde_json::json!({
        "filename": "hello.txt",
        "mime_type": "text/plain",
        "total_size": 11,
        "path": "/docs/",
        "metadata": {"owner": "test"}
    });
    let (status, upload) = request(
        &app,
        "POST",
        "/api/buckets/assets/uploads",
        Some(&token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let upload_id = upload["id"].as_str().unwrap().to_string();
    let upload_path = format!("/api/buckets/assets/uploads/{upload_id}");

    let (status, _, part) = bytes_request(
        &app,
        "PATCH",
        &upload_path,
        &token,
        "application/offset+octet-stream",
        b"hello",
        &[("upload-offset", "0")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(part["offset"], 5);

    let (status, headers, _) = bytes_request(
        &app,
        "HEAD",
        &upload_path,
        &token,
        "application/json",
        b"",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["upload-offset"], "5");

    let (status, _, done) = bytes_request(
        &app,
        "PATCH",
        &upload_path,
        &token,
        "application/offset+octet-stream",
        b" world",
        &[("upload-offset", "5")],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "finish failed: {done}");
    assert_eq!(done["status"], "complete");
    let file_id = done["file_id"].as_str().unwrap().to_string();
    assert!(!file_id.is_empty());

    let (status, list) =
        get_json(&app, "/api/buckets/assets/files?path=/docs/", Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["files"][0]["path"], "/docs/");
    assert_eq!(list["files"][0]["metadata"]["owner"], "test");

    let file_path = format!("/api/buckets/assets/files/{file_id}");
    let (status, headers, _) = bytes_request(
        &app,
        "GET",
        &file_path,
        &token,
        "application/json",
        b"",
        &[("Range", "bytes=0-4")],
    )
    .await;
    assert_eq!(status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(headers["content-range"], "bytes 0-4/11");
    assert_eq!(headers["content-length"], "5");

    let (status, headers, _) = bytes_request(
        &app,
        "HEAD",
        &file_path,
        &token,
        "application/json",
        b"",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["content-length"], "11");
    assert_eq!(headers["x-openbase-path"], "/docs/");
}

#[tokio::test]
async fn test_oversized_upload_chunk_is_rejected_without_corrupting_offset() {
    let (app, state) = test_app_with_state().await;
    let token = register_admin(&app, &state).await;
    let body = serde_json::json!({"name": "assets", "is_public": false});
    let (status, _) = request(&app, "POST", "/api/buckets", Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);

    let body = serde_json::json!({
        "filename": "exact.bin",
        "mime_type": "application/octet-stream",
        "total_size": 4
    });
    let (status, upload) = request(
        &app,
        "POST",
        "/api/buckets/assets/uploads",
        Some(&token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let upload_id = upload["id"].as_str().unwrap();
    let upload_path = format!("/api/buckets/assets/uploads/{upload_id}");

    let (status, _, _) = bytes_request(
        &app,
        "PATCH",
        &upload_path,
        &token,
        "application/offset+octet-stream",
        b"12345",
        &[("upload-offset", "0")],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, headers, _) = bytes_request(
        &app,
        "HEAD",
        &upload_path,
        &token,
        "application/json",
        b"",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["upload-offset"], "0");

    let (status, _, done) = bytes_request(
        &app,
        "PATCH",
        &upload_path,
        &token,
        "application/offset+octet-stream",
        b"1234",
        &[("upload-offset", "0")],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "exact retry failed: {done}");
    assert_eq!(done["status"], "complete");
    assert_eq!(done["offset"], 4);
}
