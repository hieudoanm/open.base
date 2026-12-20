use super::*;

#[tokio::test]
async fn test_schema_field_level_read_and_write_rules() {
    let (app, state) = test_app_with_state().await;
    let admin = register_admin(&app, &state).await;
    let (boss, boss_id) = register_user_token(&app, "boss@test.com").await;
    let (viewer, viewer_id) = register_user_token(&app, "viewer@test.com").await;

    let schema = serde_json::json!({
        "title": {"type": "string", "required": true},
        "salary": {
            "type": "number",
            "read_rule": "@request.auth.email = 'boss@test.com'",
            "write_rule": "@request.auth.email = 'boss@test.com'"
        },
        "status": {"type": "string", "default": "draft"}
    })
    .to_string();
    let body = serde_json::json!({"name": "employees", "schema": schema});
    let (status, _) = request(&app, "POST", "/api/collections", Some(&admin), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);

    for user_id in [boss_id, viewer_id] {
        let body =
            serde_json::json!({"user_id": user_id, "collection": "employees", "role": "editor"});
        let (status, _) = request(&app, "POST", "/api/permissions", Some(&admin), Some(body)).await;
        assert_eq!(status, StatusCode::CREATED);
    }

    let body = serde_json::json!({"data": {"title": "Ada", "salary": 1000}});
    let (status, created) = request(
        &app,
        "POST",
        "/api/collections/employees/records",
        Some(&admin),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["data"]["status"], "draft");
    let id = created["id"].as_str().unwrap().to_string();
    let path = format!("/api/collections/employees/records/{id}");

    let (status, boss_view) = get_json(&app, &path, Some(&boss)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(boss_view["data"]["salary"], 1000);

    let (status, viewer_view) = get_json(&app, &path, Some(&viewer)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(viewer_view["data"].get("salary").is_none());
    assert_eq!(viewer_view["data"]["title"], "Ada");

    let (status, list) = get_json(&app, "/api/collections/employees/records", Some(&viewer)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(list["records"][0]["data"].get("salary").is_none());

    let body = serde_json::json!({"data": {"salary": 2000}});
    let (status, _) = request(&app, "PATCH", &path, Some(&viewer), Some(body.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, updated) = request(&app, "PATCH", &path, Some(&boss), Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["data"]["salary"], 2000);
}
