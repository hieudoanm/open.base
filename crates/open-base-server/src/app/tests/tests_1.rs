use super::*;

#[tokio::test]
async fn test_health() {
    let app = test_app().await;
    let (status, value) = get_json(&app, "/api/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["status"], "ok");
}

#[tokio::test]
async fn test_auth_register_and_login() {
    let app = test_app().await;
    let body = serde_json::json!({"email": "test@example.com", "password": "password123"});
    let (status, value) = post_json(&app, "/api/auth/register", body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["email"], "test@example.com");

    let body = serde_json::json!({"email": "test@example.com", "password": "password123"});
    let (status, value) = post_json(&app, "/api/auth/login", body).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!value["token"].as_str().unwrap_or("").is_empty());
    assert_eq!(value["user"]["email"], "test@example.com");
}

#[tokio::test]
async fn test_auth_requires_token() {
    let app = test_app().await;
    let (status, _) = get_json(&app, "/api/collections", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_collection_crud() {
    let (app, state) = test_app_with_state().await;
    let token = register_admin(&app, &state).await;

    let body = serde_json::json!({"name": "posts", "schema": "{\"title\":\"string\"}"});
    let (status, _) = request(&app, "POST", "/api/collections", Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, value) = get_json(&app, "/api/collections", Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    let cols = value.as_array().unwrap();
    // one data collection + the synthetic `users` auth collection
    assert_eq!(cols.len(), 2);
    assert!(
        cols.iter()
            .any(|c| c["name"] == "users" && c["type"] == "auth")
    );

    let (status, value) = request(&app, "GET", "/api/collections/posts", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["name"], "posts");

    let (status, _) = request(&app, "DELETE", "/api/collections/posts", Some(&token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = request(&app, "GET", "/api/collections/posts", Some(&token), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_record_crud() {
    let (app, state) = test_app_with_state().await;
    let token = register_admin(&app, &state).await;

    let body = serde_json::json!({"name": "items"});
    let (status, _) = request(&app, "POST", "/api/collections", Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);

    let body = serde_json::json!({"data": {"name": "item1", "value": 42}});
    let (status, value) = request(
        &app,
        "POST",
        "/api/collections/items/records",
        Some(&token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let rec_id = value["id"].as_str().unwrap_or("").to_string();
    assert!(!rec_id.is_empty());

    let (status, value) = request(
        &app,
        "GET",
        &format!("/api/collections/items/records/{rec_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["id"], rec_id);

    let (status, value) = get_json(
        &app,
        "/api/collections/items/records?page=1&per_page=20",
        Some(&token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["total"], 1);

    let body = serde_json::json!({"data": {"name": "item1-updated", "value": 99}});
    let (status, _) = request(
        &app,
        "PATCH",
        &format!("/api/collections/items/records/{rec_id}"),
        Some(&token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = request(
        &app,
        "DELETE",
        &format!("/api/collections/items/records/{rec_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = request(
        &app,
        "GET",
        &format!("/api/collections/items/records/{rec_id}"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_record_patch_merges_and_put_replaces() {
    let (app, state) = test_app_with_state().await;
    let token = register_admin(&app, &state).await;

    let body = serde_json::json!({"name": "items"});
    let (status, _) = request(&app, "POST", "/api/collections", Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);

    let body = serde_json::json!({"data": {"name": "item1", "value": 42, "nested": {"a": 1, "keep": true}}});
    let (status, value) = request(
        &app,
        "POST",
        "/api/collections/items/records",
        Some(&token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let rec_id = value["id"].as_str().unwrap().to_string();
    let path = format!("/api/collections/items/records/{rec_id}");

    // PATCH recursively merges objects: absent fields are preserved.
    let body = serde_json::json!({"data": {"value": 99, "nested": {"a": 2}}});
    let (status, value) = request(&app, "PATCH", &path, Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["data"]["name"], "item1");
    assert_eq!(value["data"]["value"], 99);
    assert_eq!(value["data"]["nested"]["a"], 2);
    assert_eq!(value["data"]["nested"]["keep"], true);

    // PUT is wholesale replacement: omitted fields disappear.
    let body = serde_json::json!({"data": {"name": "replacement"}});
    let (status, value) = request(&app, "PUT", &path, Some(&token), Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(value["data"]["name"], "replacement");
    assert!(value["data"].get("value").is_none());
    assert!(value["data"].get("nested").is_none());
}

#[tokio::test]
async fn test_persistent_sessions_refresh_rotation_and_revocation() {
    let app = test_app().await;
    let body = serde_json::json!({"email": "session@test.com", "password": "password123"});
    let (status, _) = post_json(&app, "/api/auth/register", body.clone()).await;
    assert_eq!(status, StatusCode::OK);
    let (status, login) = post_json(&app, "/api/auth/login", body).await;
    assert_eq!(status, StatusCode::OK);
    let access = login["token"].as_str().unwrap().to_string();
    let refresh = login["refresh_token"].as_str().unwrap().to_string();
    let session_id = login["session_id"].as_str().unwrap().to_string();
    assert!(!refresh.is_empty());
    assert!(!session_id.is_empty());

    let (status, rotated) = request(
        &app,
        "POST",
        "/api/auth/refresh",
        None,
        Some(serde_json::json!({"refresh_token": refresh})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let rotated_refresh = rotated["refresh_token"].as_str().unwrap().to_string();
    assert_ne!(rotated_refresh, refresh);
    assert_eq!(rotated["session_id"], session_id);

    // Rotation is one-time: replaying the old refresh token is rejected.
    let (status, _) = request(
        &app,
        "POST",
        "/api/auth/refresh",
        None,
        Some(serde_json::json!({"refresh_token": refresh})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let new_access = rotated["token"].as_str().unwrap().to_string();
    let (status, sessions) = get_json(&app, "/api/auth/sessions", Some(&new_access)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sessions.as_array().unwrap().len(), 1);
    assert_eq!(sessions[0]["id"], session_id);
    assert_eq!(sessions[0]["revoked_at"], "");
    assert!(!sessions[0]["last_used_at"].as_str().unwrap().is_empty());

    let (status, _) = request(
        &app,
        "DELETE",
        &format!("/api/auth/sessions/{session_id}"),
        Some(&new_access),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _) = request(
        &app,
        "POST",
        "/api/auth/refresh",
        None,
        Some(serde_json::json!({"refresh_token": rotated_refresh})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Access JWTs are bound to the server-side session, so revocation also
    // prevents further API use even before the JWT expiry.
    let (status, _) = get_json(&app, "/api/auth/sessions", Some(&access)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_duplicate_email() {
    let app = test_app().await;
    let body = serde_json::json!({"email": "dup@test.com", "password": "password123"});
    let (status, _) = post_json(&app, "/api/auth/register", body.clone()).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = post_json(&app, "/api/auth/register", body).await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn test_missing_auth_fields() {
    let app = test_app().await;
    let cases = vec![
        (serde_json::json!({}), StatusCode::BAD_REQUEST),
        (
            serde_json::json!({"email": "test@test.com"}),
            StatusCode::BAD_REQUEST,
        ),
        (
            serde_json::json!({"password": "test"}),
            StatusCode::BAD_REQUEST,
        ),
        (
            serde_json::json!({"email": "test@test.com", "password": "123"}),
            StatusCode::BAD_REQUEST,
        ),
    ];
    for (body, expected) in cases {
        let (status, _) = post_json(&app, "/api/auth/register", body).await;
        assert_eq!(status, expected);
    }
}

#[tokio::test]
async fn test_collection_not_found() {
    let (app, state) = test_app_with_state().await;
    let token = register_admin(&app, &state).await;

    let (status, _) = request(
        &app,
        "GET",
        "/api/collections/nonexistent",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let body = serde_json::json!({"data": {}});
    let (status, _) = request(
        &app,
        "POST",
        "/api/collections/nonexistent/records",
        Some(&token),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
