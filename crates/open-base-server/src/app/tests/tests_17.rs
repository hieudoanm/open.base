use super::*;

#[tokio::test]
async fn test_first_user_is_bootstrapped_as_admin() {
    let app = test_app().await;
    let token = register_token(&app).await;

    let (status, permissions) = get_json(&app, "/api/permissions", Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        permissions.as_array().is_some_and(|permissions| {
            permissions
                .iter()
                .any(|p| p["collection"] == "*" && p["role"] == "admin")
        }),
        "first registered user should receive global admin"
    );
}

#[tokio::test]
async fn test_permissions_management_requires_global_admin() {
    let app = test_app().await;
    let (admin, _) = register_user_token(&app, "owner@test.com").await;
    let (member, member_id) = register_user_token(&app, "member@test.com").await;

    let escalate = serde_json::json!({
        "user_id": member_id,
        "collection": "*",
        "role": "admin"
    });
    let (status, _) = request(
        &app,
        "POST",
        "/api/permissions",
        Some(&member),
        Some(escalate),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _) = get_json(&app, "/api/permissions", Some(&member)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let grant = serde_json::json!({
        "user_id": member_id,
        "collection": "posts",
        "role": "viewer"
    });
    let (status, _) = request(&app, "POST", "/api/permissions", Some(&admin), Some(grant)).await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, permissions) = get_json(&app, "/api/permissions", Some(&admin)).await;
    assert_eq!(status, StatusCode::OK);
    let permission_id = permissions
        .as_array()
        .and_then(|items| {
            items
                .iter()
                .find(|p| p["collection"] == "posts")
                .and_then(|p| p["id"].as_str())
        })
        .expect("granted permission should exist")
        .to_string();

    let (status, _) = request(
        &app,
        "DELETE",
        &format!("/api/permissions/{permission_id}"),
        Some(&member),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn test_permission_target_user_must_exist() {
    let app = test_app().await;
    let (admin, _) = register_user_token(&app, "owner@test.com").await;
    let body = serde_json::json!({
        "user_id": "missing-user",
        "collection": "posts",
        "role": "viewer"
    });
    let (status, _) = request(&app, "POST", "/api/permissions", Some(&admin), Some(body)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_operational_resources_require_global_admin() {
    let app = test_app().await;
    let (_admin, _) = register_user_token(&app, "owner@test.com").await;
    let (member, _) = register_user_token(&app, "member@test.com").await;

    for (method, path, body) in [
        ("GET", "/api/cache", None),
        (
            "POST",
            "/api/cache",
            Some(serde_json::json!({"key": "k", "value": "v"})),
        ),
        ("GET", "/api/webhooks", None),
        ("GET", "/api/secrets", None),
        ("GET", "/api/cronjobs", None),
    ] {
        let (status, _) = request(&app, method, path, Some(&member), body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{method} {path}");
    }
}

#[tokio::test]
async fn test_export_import_and_ws_audit_require_global_admin() {
    let app = test_app().await;
    let (_admin, _) = register_user_token(&app, "owner@test.com").await;
    let (member, _) = register_user_token(&app, "member@test.com").await;

    for path in ["/api/export", "/api/websockets", "/api/websockets/messages"] {
        let (status, _) = get_json(&app, path, Some(&member)).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}");
    }

    let (status, _) = request(
        &app,
        "POST",
        "/api/import",
        Some(&member),
        Some(serde_json::json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}
