use super::*;

async fn create_collection(app: &Router, token: &str, name: &str, schema: Value) {
    let body = serde_json::json!({"name": name, "schema": schema.to_string()});
    let (status, _) = request(app, "POST", "/api/collections", Some(token), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
}

async fn grant(app: &Router, admin: &str, user_id: &str, collection: &str, role: &str) {
    let body = serde_json::json!({"user_id": user_id, "collection": collection, "role": role});
    let (status, _) = request(app, "POST", "/api/permissions", Some(admin), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
}

#[tokio::test]
async fn test_expand_uses_schema_relations_and_target_authorization() {
    let (app, state) = test_app_with_state().await;
    let admin = register_admin(&app, &state).await;
    let (viewer, viewer_id) = register_user_token(&app, "viewer@test.com").await;

    create_collection(
        &app,
        &admin,
        "authors",
        serde_json::json!({
            "name": "string",
            "secret": {
                "type": "string",
                "read_rule": "@request.auth.email = 'missing@example.com'"
            }
        }),
    )
    .await;
    create_collection(
        &app,
        &admin,
        "posts",
        serde_json::json!({
            "title": "string",
            "author": {"type": "relation", "relation": "authors"}
        }),
    )
    .await;
    grant(&app, &admin, &viewer_id, "posts", "viewer").await;

    let (status, _) = request(
        &app,
        "POST",
        "/api/collections/authors/records",
        Some(&admin),
        Some(serde_json::json!({"id": "a1", "data": {"name": "Ada", "secret": "hidden"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, _) = request(
        &app,
        "POST",
        "/api/collections/posts/records",
        Some(&admin),
        Some(serde_json::json!({"id": "p1", "data": {"title": "Post", "author": "a1"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    // Without target-collection permission the expansion fails closed.
    let (status, page) = get_json(
        &app,
        "/api/collections/posts/records?expand=author",
        Some(&viewer),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(page["records"][0]["data"].get("expand_author").is_none());

    // Once target reads are allowed, schema metadata resolves the bare id and
    // target field-level masks still apply.
    grant(&app, &admin, &viewer_id, "authors", "viewer").await;
    let (status, page) = get_json(
        &app,
        "/api/collections/posts/records?expand=author",
        Some(&viewer),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let expanded = &page["records"][0]["data"]["expand_author"];
    assert_eq!(expanded["collection"], "authors");
    assert_eq!(expanded["data"]["name"], "Ada");
    assert!(expanded["data"].get("secret").is_none());

    // Target row rules are evaluated per expanded row as well.
    let (status, _) = request(
        &app,
        "PATCH",
        "/api/collections/authors",
        Some(&admin),
        Some(serde_json::json!({"view_rule": "id = 'never'"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, page) = get_json(
        &app,
        "/api/collections/posts/records?expand=author",
        Some(&viewer),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(page["records"][0]["data"].get("expand_author").is_none());
}

#[tokio::test]
async fn test_scalar_record_documents_are_rejected() {
    let (app, state) = test_app_with_state().await;
    let admin = register_admin(&app, &state).await;
    create_collection(&app, &admin, "documents", serde_json::json!({})).await;

    let (status, _) = request(
        &app,
        "POST",
        "/api/collections/documents/records",
        Some(&admin),
        Some(serde_json::json!({"data": "not-an-object"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, created) = request(
        &app,
        "POST",
        "/api/collections/documents/records",
        Some(&admin),
        Some(serde_json::json!({"data": {"ok": true}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_str().unwrap();
    let (status, _) = request(
        &app,
        "PATCH",
        &format!("/api/collections/documents/records/{id}"),
        Some(&admin),
        Some(serde_json::json!({"data": ["not", "an", "object"]})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_sse_streams_require_authentication() {
    let (app, state) = test_app_with_state().await;
    for path in [
        "/api/notifications/stream",
        "/api/logs/stream",
        "/api/pubsub/events/stream",
    ] {
        let req = Request::builder()
            .method("GET")
            .uri(path)
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED, "{path}");
    }

    let admin = register_admin(&app, &state).await;
    let (status, _) = request(
        &app,
        "POST",
        "/api/pubsub/topics",
        Some(&admin),
        Some(serde_json::json!({"name": "events"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    for path in [
        "/api/notifications/stream",
        "/api/logs/stream",
        "/api/pubsub/events/stream",
    ] {
        let req = Request::builder()
            .method("GET")
            .uri(path)
            .header("Authorization", format!("Bearer {admin}"))
            .body(Body::empty())
            .unwrap();
        let resp = app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "{path}");
    }
}
