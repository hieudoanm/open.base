use super::*;

use crate::handlers::AppState;

fn test_state(hub: std::sync::Arc<RwLock<SSEHub>>) -> std::sync::Arc<AppState> {
    let tmp_dir = std::env::temp_dir().join(format!(
        "open-base-test-notifications-{}",
        uuid::Uuid::new_v4()
    ));
    let _ = std::fs::create_dir_all(&tmp_dir);
    let pool = deadpool::managed::Pool::builder(open_base_core::db::ConnectionManager {
        path: tmp_dir.join("test.db"),
    })
    .build()
    .unwrap();
    std::sync::Arc::new(AppState {
        db: pool,
        storage_dir: tmp_dir,
        http_client: reqwest::Client::new(),
        secrets_key: vec![1, 2, 3, 4],
        ws_hub: crate::websocket::new_ws_hub(),
        cache: std::sync::Arc::new(open_base_kv::cache::CacheStore::new()),
        sse_hub: hub,
        log_hub: crate::log::new_log_hub(),
        pubsub_hub: crate::pubsub::new_pubsub_hub(),
        rate_limiter: std::sync::Arc::new(crate::rate_limit::RateLimiter::new(200.0, 100.0)),
    })
}

#[test]
fn new_sse_hub_creates_empty_hub() {
    let hub = new_sse_hub();
    let guard = hub.try_read().unwrap();
    assert!(guard.clients.is_empty());
}

#[tokio::test]
async fn broadcast_notification_sends_raw_json_to_clients() {
    let hub = new_sse_hub();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();

    hub.write()
        .await
        .clients
        .insert("test-id".into(), SSEClient { sender: tx });

    let notification = Notification {
        id: "n1".into(),
        title: "Test".into(),
        body: "Body".into(),
        ntype: "info".into(),
        is_read: false,
        created_at: "2025-01-01T00:00:00Z".into(),
    };
    let expected = serde_json::to_string(&notification).unwrap();
    let state = test_state(hub);

    broadcast_notification(&state, &notification).await;

    let received = rx.recv().await.unwrap();
    assert_eq!(received, expected);
    serde_json::from_str::<serde_json::Value>(&received).expect("payload should be JSON");
}

#[tokio::test]
async fn broadcast_notification_with_multiple_clients() {
    let hub = new_sse_hub();
    let (tx1, mut rx1) = tokio::sync::mpsc::unbounded_channel::<String>();
    let (tx2, mut rx2) = tokio::sync::mpsc::unbounded_channel::<String>();

    {
        let mut guard = hub.write().await;
        guard
            .clients
            .insert("client-1".into(), SSEClient { sender: tx1 });
        guard
            .clients
            .insert("client-2".into(), SSEClient { sender: tx2 });
    }

    let notification = Notification {
        id: "n2".into(),
        title: "Broadcast".into(),
        body: "To all".into(),
        ntype: "warning".into(),
        is_read: false,
        created_at: "2025-06-01T00:00:00Z".into(),
    };
    let state = test_state(hub);

    broadcast_notification(&state, &notification).await;

    let received1 = rx1.recv().await.unwrap();
    let received2 = rx2.recv().await.unwrap();
    assert_eq!(received1, received2);
    assert!(received1.contains("\"type\":\"warning\""));
}

#[tokio::test]
async fn broadcast_notification_empty_hub_does_not_panic() {
    let hub = new_sse_hub();
    let notification = Notification {
        id: "n3".into(),
        title: "Ghost".into(),
        body: "".into(),
        ntype: "error".into(),
        is_read: false,
        created_at: "2025-03-15T00:00:00Z".into(),
    };
    let state = test_state(hub);

    broadcast_notification(&state, &notification).await;
}

#[tokio::test]
async fn broadcast_notification_removes_disconnected_clients() {
    let hub = new_sse_hub();
    let (tx_alive, mut rx_alive) = tokio::sync::mpsc::unbounded_channel::<String>();
    let (tx_dead, rx_dead) = tokio::sync::mpsc::unbounded_channel::<String>();
    {
        let mut guard = hub.write().await;
        guard
            .clients
            .insert("alive".into(), SSEClient { sender: tx_alive });
        guard
            .clients
            .insert("dead".into(), SSEClient { sender: tx_dead });
    }
    drop(rx_dead);
    let notification = Notification {
        id: "n4".into(),
        title: "Cleanup".into(),
        body: "".into(),
        ntype: "info".into(),
        is_read: false,
        created_at: "2025-03-15T00:00:00Z".into(),
    };
    let state = test_state(hub.clone());

    broadcast_notification(&state, &notification).await;

    assert!(rx_alive.try_recv().is_ok());
    assert!(hub.read().await.clients.contains_key("alive"));
    assert!(!hub.read().await.clients.contains_key("dead"));
}

#[tokio::test]
async fn client_removal_after_disconnect() {
    let hub = new_sse_hub();
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel::<String>();

    hub.write()
        .await
        .clients
        .insert("remove-me".into(), SSEClient { sender: tx });

    assert!(hub.read().await.clients.contains_key("remove-me"));

    hub.write().await.clients.remove("remove-me");

    assert!(!hub.read().await.clients.contains_key("remove-me"));
}

#[test]
fn validate_notification_type_info() {
    assert!(validate_notification_type("info"));
}

#[test]
fn validate_notification_type_success() {
    assert!(validate_notification_type("success"));
}

#[test]
fn validate_notification_type_warning() {
    assert!(validate_notification_type("warning"));
}

#[test]
fn validate_notification_type_error() {
    assert!(validate_notification_type("error"));
}

#[test]
fn validate_notification_type_rejects_uppercase() {
    assert!(!validate_notification_type("ERROR"));
}

#[test]
fn validate_notification_type_rejects_empty() {
    assert!(!validate_notification_type(""));
}

#[test]
fn validate_notification_type_rejects_invalid() {
    assert!(!validate_notification_type("invalid"));
}
