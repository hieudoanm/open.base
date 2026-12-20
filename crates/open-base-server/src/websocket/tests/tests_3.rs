use super::*;
use axum::extract::ws::Message;
use tokio::sync::mpsc;

async fn client(
    hub: &std::sync::Arc<RwLock<WSHub>>,
    id: &str,
    subs: Vec<(&str, Option<&str>)>,
    auth: Option<WSAuth>,
) -> mpsc::UnboundedReceiver<Message> {
    let (tx, rx) = mpsc::unbounded_channel();
    let map: std::collections::HashMap<String, Option<String>> = subs
        .iter()
        .map(|(c, f)| (c.to_string(), f.map(str::to_string)))
        .collect();
    hub.write()
        .await
        .clients
        .insert(id.to_string(), consumer(tx, map, auth));
    rx
}

type SharedConn = std::sync::Arc<std::sync::Mutex<rusqlite::Connection>>;

fn shared_conn() -> SharedConn {
    std::sync::Arc::new(std::sync::Mutex::new(memory_conn()))
}

async fn send_frame(hub: std::sync::Arc<RwLock<WSHub>>, conn: SharedConn, id: &str, text: String) {
    let id = id.to_string();
    tokio::task::spawn_blocking(move || {
        let conn = conn.lock().unwrap_or_else(|e| e.into_inner());
        crate::websocket::frames::handle_client_frame(&id, &text, &hub, &conn);
    })
    .await
    .unwrap();
}

async fn recv_json(rx: &mut mpsc::UnboundedReceiver<Message>) -> Value {
    let msg = rx.recv().await.unwrap();
    let Message::Text(text) = msg else {
        panic!("expected text")
    };
    serde_json::from_str(&text).unwrap()
}

#[tokio::test]
async fn broadcast_record_change_honors_subscription_filter() {
    let conn = memory_conn();
    add_collection(&conn, "posts", "");
    grant_role(&conn, "match", "posts", "viewer");
    grant_role(&conn, "skip", "posts", "viewer");
    let auth_match = ws_auth(&conn, "match", "match@example.com");
    let auth_skip = ws_auth(&conn, "skip", "skip@example.com");

    let hub = new_ws_hub();
    let mut rx_match = client(
        &hub,
        "match",
        vec![("posts", Some("views > 50"))],
        Some(auth_match),
    )
    .await;
    let mut rx_skip = client(
        &hub,
        "skip",
        vec![("posts", Some("views < 50"))],
        Some(auth_skip),
    )
    .await;

    let rec = serde_json::json!({"id": "r1", "data": {"views": 100}});
    broadcast_for_test(&hub, &conn, "posts", "create", &rec, None).await;
    assert!(rx_match.recv().await.is_some());
    assert!(rx_skip.try_recv().is_err());

    let rec2 = serde_json::json!({"id": "r2", "data": {"views": 10}});
    broadcast_for_test(&hub, &conn, "posts", "create", &rec2, None).await;
    assert!(rx_skip.recv().await.is_some());
    assert!(rx_match.try_recv().is_err());
}

#[tokio::test]
async fn presence_join_state_leave() {
    let hub = new_ws_hub();
    let conn = shared_conn();
    let mut rx1 = client(&hub, "c1", vec![], None).await;
    let mut rx2 = client(&hub, "c2", vec![], None).await;

    let frame =
        |action: &str, extra: &str| format!(r#"{{"action":"{action}","channel":"room"{extra}}}"#);

    send_frame(hub.clone(), conn.clone(), "c1", frame("presence_join", "")).await;
    let v = recv_json(&mut rx1).await;
    assert_eq!(v["type"], "presence");
    assert_eq!(v["action"], "join");

    send_frame(
        hub.clone(),
        conn.clone(),
        "c2",
        frame("presence", r#","state":{"cursor":1}"#),
    )
    .await;
    for rx in [&mut rx1, &mut rx2] {
        let v = recv_json(rx).await;
        assert_eq!(v["action"], "state");
        assert_eq!(v["state"]["cursor"], 1);
    }

    crate::websocket::frames::presence_leave_all(&hub, "c1").await;
    let v = recv_json(&mut rx2).await;
    assert_eq!(v["action"], "leave");
    assert_eq!(v["client"], "c1");
    assert!(rx1.try_recv().is_err());
}

#[tokio::test]
async fn subscribe_requires_authentication_and_collection_viewer_role() {
    let conn = shared_conn();
    {
        let conn = conn.lock().unwrap();
        add_collection(&conn, "posts", "");
        grant_role(&conn, "viewer", "posts", "viewer");
    }
    let hub = new_ws_hub();
    let mut rx = client(&hub, "c1", vec![], None).await;

    send_frame(
        hub.clone(),
        conn.clone(),
        "c1",
        r#"{"action":"subscribe","collection":"posts"}"#.to_string(),
    )
    .await;
    let v = recv_json(&mut rx).await;
    assert_eq!(v["type"], "error");
    assert_eq!(v["error"], "authentication required");

    send_frame(
        hub.clone(),
        conn.clone(),
        "c1",
        r#"{"action":"auth","token":"bad"}"#.to_string(),
    )
    .await;
    let v = recv_json(&mut rx).await;
    assert_eq!(v["type"], "error");
    assert_eq!(v["error"], "invalid token");

    let denied_token = crate::auth::issue_token("denied", "denied@example.com").unwrap();
    send_frame(
        hub.clone(),
        conn.clone(),
        "c1",
        format!(r#"{{"action":"auth","token":"{denied_token}"}}"#),
    )
    .await;
    assert_eq!(recv_json(&mut rx).await["status"], "ok");
    send_frame(
        hub.clone(),
        conn.clone(),
        "c1",
        r#"{"action":"subscribe","collection":"posts"}"#.to_string(),
    )
    .await;
    let v = recv_json(&mut rx).await;
    assert_eq!(v["type"], "error");
    assert_eq!(v["error"], "insufficient permissions");

    let viewer_token = crate::auth::issue_token("viewer", "viewer@example.com").unwrap();
    send_frame(
        hub.clone(),
        conn.clone(),
        "c1",
        format!(r#"{{"action":"auth","token":"{viewer_token}"}}"#),
    )
    .await;
    assert_eq!(recv_json(&mut rx).await["status"], "ok");
    send_frame(
        hub.clone(),
        conn.clone(),
        "c1",
        r#"{"action":"subscribe","collection":"posts"}"#.to_string(),
    )
    .await;
    let v = recv_json(&mut rx).await;
    assert_eq!(v["type"], "subscribe");
    assert_eq!(v["status"], "ok");
}

#[tokio::test]
async fn private_presence_channels_require_authentication() {
    let conn = shared_conn();
    let hub = new_ws_hub();
    let mut rx = client(&hub, "c1", vec![], None).await;

    send_frame(
        hub.clone(),
        conn.clone(),
        "c1",
        r#"{"action":"presence_join","channel":"private:room"}"#.to_string(),
    )
    .await;
    let v = recv_json(&mut rx).await;
    assert_eq!(v["type"], "error");
    assert_eq!(v["error"], "authentication required for private channel");

    let token = crate::auth::issue_token("u1", "u1@example.com").unwrap();
    send_frame(
        hub.clone(),
        conn.clone(),
        "c1",
        format!(r#"{{"action":"auth","token":"{token}"}}"#),
    )
    .await;
    assert_eq!(recv_json(&mut rx).await["status"], "ok");

    send_frame(
        hub.clone(),
        conn.clone(),
        "c1",
        r#"{"action":"presence_join","channel":"private:room"}"#.to_string(),
    )
    .await;
    let v = recv_json(&mut rx).await;
    assert_eq!(v["type"], "presence");
    assert_eq!(v["action"], "join");
    assert_eq!(v["channel"], "private:room");
}
