use super::*;

use crate::handlers::AppState;

fn test_state(hub: std::sync::Arc<RwLock<SSEHub>>) -> std::sync::Arc<AppState> {
    let tmp_dir =
        std::env::temp_dir().join(format!("open-base-test-logs-{}", uuid::Uuid::new_v4()));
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
        sse_hub: crate::notification::new_sse_hub(),
        log_hub: hub,
        pubsub_hub: crate::pubsub::new_pubsub_hub(),
        rate_limiter: std::sync::Arc::new(crate::rate_limit::RateLimiter::new(200.0, 100.0)),
    })
}

#[test]
fn new_log_hub_creates_non_null_hub() {
    let hub = new_log_hub();
    assert!(hub.try_read().is_ok());
}

#[test]
fn new_log_hub_starts_with_empty_clients() {
    let hub = new_log_hub();
    let guard = hub.try_read().unwrap();
    assert!(guard.clients.is_empty());
}

#[test]
fn new_log_hub_read_write_roundtrip() {
    let hub = new_log_hub();
    {
        let mut guard = hub.try_write().unwrap();
        guard.clients.insert(
            "test-id".into(),
            SSEClient {
                sender: tokio::sync::mpsc::unbounded_channel().0,
            },
        );
    }
    let guard = hub.try_read().unwrap();
    assert_eq!(guard.clients.len(), 1);
    assert!(guard.clients.contains_key("test-id"));
}

#[tokio::test]
async fn hub_broadcast_sends_to_all_clients() {
    let hub = new_log_hub();
    let entry = LogEntry {
        id: "log_1".into(),
        level: "info".into(),
        message: "test message".into(),
        meta: "{}".into(),
        created_at: "2025-01-01T00:00:00Z".into(),
    };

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

    let expected = serde_json::to_string(&entry).unwrap_or_default();
    let state = test_state(hub);
    broadcast_log(&state, &entry).await;

    let received1 = rx1.try_recv().expect("client-1 should receive message");
    let received2 = rx2.try_recv().expect("client-2 should receive message");
    assert_eq!(received1, expected);
    assert_eq!(received2, expected);
    serde_json::from_str::<serde_json::Value>(&received1).expect("payload should be JSON");
}

#[tokio::test]
async fn hub_broadcast_skips_disconnected_clients() {
    let hub = new_log_hub();
    let entry = LogEntry {
        id: "log_2".into(),
        level: "warn".into(),
        message: "disconnect test".into(),
        meta: "{}".into(),
        created_at: "2025-01-01T00:00:00Z".into(),
    };

    let (tx1, mut rx1) = tokio::sync::mpsc::unbounded_channel::<String>();
    let (tx2, rx2) = tokio::sync::mpsc::unbounded_channel::<String>();

    {
        let mut guard = hub.write().await;
        guard
            .clients
            .insert("client-alive".into(), SSEClient { sender: tx1 });
        guard
            .clients
            .insert("client-dead".into(), SSEClient { sender: tx2 });
    }

    drop(rx2);

    let expected = serde_json::to_string(&entry).unwrap_or_default();
    let state = test_state(hub.clone());
    broadcast_log(&state, &entry).await;

    let received = rx1.try_recv().expect("alive client should receive message");
    assert_eq!(received, expected);
    assert!(hub.read().await.clients.contains_key("client-alive"));
    assert!(!hub.read().await.clients.contains_key("client-dead"));
}

#[test]
fn validate_log_level_debug() {
    assert!(validate_log_level("debug"));
}

#[test]
fn validate_log_level_info() {
    assert!(validate_log_level("info"));
}

#[test]
fn validate_log_level_warn() {
    assert!(validate_log_level("warn"));
}

#[test]
fn validate_log_level_error() {
    assert!(validate_log_level("error"));
}

#[test]
fn validate_log_level_rejects_uppercase() {
    assert!(!validate_log_level("INFO"));
}

#[test]
fn validate_log_level_rejects_empty() {
    assert!(!validate_log_level(""));
}

#[test]
fn validate_log_level_rejects_invalid() {
    assert!(!validate_log_level("invalid"));
}
