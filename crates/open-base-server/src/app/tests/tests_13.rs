use super::*;

#[tokio::test]
async fn test_scoped_api_keys_authenticate_and_restrict_machine_clients() {
    let (app, state) = test_app_with_state().await;
    let admin = register_admin(&app, &state).await;
    let body = serde_json::json!({"name": "notes"});
    let (status, _) = request(&app, "POST", "/api/collections", Some(&admin), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
    let body = serde_json::json!({"id": "n1", "data": {"title": "hello"}});
    let (status, _) = request(
        &app,
        "POST",
        "/api/collections/notes/records",
        Some(&admin),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let body = serde_json::json!({"name": "reader", "scopes": ["records:read"]});
    let (status, created) = request(&app, "POST", "/api/api-keys", Some(&admin), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
    let plaintext = created["plaintext"].as_str().unwrap().to_string();
    assert!(plaintext.starts_with("obk_"));
    assert!(!created.get("key_hash").is_some());
    let key_id = created["id"].as_str().unwrap().to_string();

    let (status, page) = get_json(&app, "/api/collections/notes/records", Some(&plaintext)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["records"][0]["id"], "n1");

    let body = serde_json::json!({"data": {"title": "denied"}});
    let (status, _) = request(
        &app,
        "POST",
        "/api/collections/notes/records",
        Some(&plaintext),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Machine credentials cannot create or rotate machine credentials.
    let body = serde_json::json!({"name": "nested", "scopes": ["*"]});
    let (status, _) = request(&app, "POST", "/api/api-keys", Some(&plaintext), Some(body)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, keys) = get_json(&app, "/api/api-keys", Some(&admin)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(keys[0]["id"], key_id);
    assert!(!keys[0]["last_used_at"].as_str().unwrap().is_empty());

    let (status, _) = request(
        &app,
        "DELETE",
        &format!("/api/api-keys/{key_id}"),
        Some(&admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = get_json(&app, "/api/collections/notes/records", Some(&plaintext)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}
