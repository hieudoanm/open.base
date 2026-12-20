use super::*;

#[tokio::test]
async fn test_passkey_registration_challenge_and_empty_login() {
    let (app, state) = test_app_with_state().await;
    let token = register_admin(&app, &state).await;
    let (status, challenge) = request(
        &app,
        "POST",
        "/api/auth/passkeys/register/start",
        Some(&token),
        Some(serde_json::json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!challenge["challenge_id"].as_str().unwrap().is_empty());
    assert!(challenge["public_key"]["challenge"].is_string());

    let (status, passkeys) = get_json(&app, "/api/auth/passkeys", Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(passkeys.as_array().unwrap().len(), 0);

    let (status, _) = request(
        &app,
        "POST",
        "/api/auth/passkeys/login/start",
        None,
        Some(serde_json::json!({"email": "admin@test.com"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

async fn discovery_server() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        if let Ok((mut socket, _)) = listener.accept().await {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let mut buf = vec![0; 4096];
            let _ = socket.read(&mut buf).await;
            let body = serde_json::json!({
                "authorization_endpoint": "https://issuer.example/authorize",
                "token_endpoint": "https://issuer.example/token",
                "userinfo_endpoint": "https://issuer.example/userinfo"
            })
            .to_string();
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn test_generic_oidc_discovery_provider_redirects() {
    let (app, state) = test_app_with_state().await;
    let issuer = discovery_server().await;
    {
        let conn = state.db.get().await.unwrap();
        db::set_setting(&conn, "oidc_acme_issuer", &issuer).unwrap();
        db::set_setting(&conn, "oidc_acme_client_id", "client-id").unwrap();
        db::set_setting(&conn, "oidc_acme_client_secret", "secret").unwrap();
        db::set_setting(&conn, "app_url", "http://localhost:8080").unwrap();
    }
    let req = Request::builder()
        .method("GET")
        .uri("/api/auth/oauth/acme")
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::TEMPORARY_REDIRECT);
    let location = resp.headers()["location"].to_str().unwrap();
    assert!(location.starts_with("https://issuer.example/authorize?"));
    assert!(location.contains("client_id=client-id"));
}
