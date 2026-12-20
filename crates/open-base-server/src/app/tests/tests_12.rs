use super::*;

#[tokio::test]
async fn test_function_host_bindings_policy_logs_and_async() {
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

    let code = r#"function handler(input) {
      const rec = openbase.records.get('notes', input.input.id);
      openbase.cache.set('seen-title', rec.data.title);
      return { title: rec.data.title };
    }"#;
    let body = serde_json::json!({"name": "read-note", "code": code, "allow_write": true});
    let (status, func) = request(&app, "POST", "/api/functions", Some(&admin), Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(func["invocation_policy"], "authenticated");
    assert_eq!(func["allow_write"], true);

    // The default invocation policy is authenticated.
    let body = serde_json::json!({"input": {"id": "n1"}});
    let (status, _) = request(
        &app,
        "POST",
        "/api/functions/read-note",
        None,
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, out) = request(
        &app,
        "POST",
        "/api/functions/read-note",
        Some(&admin),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "invoke failed: {out}");
    assert_eq!(out["result"]["title"], "hello");
    {
        let conn = state.db.get().await.unwrap();
        let cached = state.cache.get(&conn, "seen-title").unwrap().unwrap();
        assert_eq!(cached.value, "hello");
    }

    let (status, out) = request(
        &app,
        "POST",
        "/api/functions/read-note/async",
        Some(&admin),
        Some(serde_json::json!({"input": {"id": "n1"}})),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let invocation = out["id"].as_str().unwrap().to_string();
    let mut final_status = String::new();
    for _ in 0..30 {
        let (status, log) = get_json(
            &app,
            &format!("/api/function-invocations/{invocation}"),
            Some(&admin),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        final_status = log["status"].as_str().unwrap().to_string();
        if final_status != "running" {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(final_status, "success");

    let (status, logs) = get_json(&app, "/api/functions/read-note/logs", Some(&admin)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(logs.as_array().unwrap().len() >= 2);
}

#[tokio::test]
async fn test_function_host_capabilities_are_denied_by_default() {
    let (app, state) = test_app_with_state().await;
    let admin = register_admin(&app, &state).await;
    let code = r#"function handler() {
      try { openbase.records.create('notes', {x: 1}); return 'write-allowed'; }
      catch (e) { return String(e.message); }
    }"#;
    let body = serde_json::json!({"name": "cap-test", "code": code, "invocation_policy": "admin"});
    let (status, _) = request(&app, "POST", "/api/functions", Some(&admin), Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    let (status, out) = request(
        &app,
        "POST",
        "/api/functions/cap-test",
        Some(&admin),
        Some(serde_json::json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        out["result"]
            .as_str()
            .unwrap()
            .contains("write host binding is disabled")
    );
}
