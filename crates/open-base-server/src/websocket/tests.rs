use super::*;
use axum::Router;
use axum::routing::get;
use futures::{SinkExt, StreamExt};
use tower::ServiceExt;

fn memory_conn() -> rusqlite::Connection {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    open_base_core::db::migrate_db(&conn).unwrap();
    conn
}

fn ws_auth(conn: &rusqlite::Connection, user_id: &str, email: &str) -> WSAuth {
    WSAuth {
        user_id: user_id.to_string(),
        email: email.to_string(),
        ctx: crate::rbac::auth_ctx(conn, user_id, email),
        session_id: String::new(),
    }
}

fn grant_role(conn: &rusqlite::Connection, user_id: &str, collection: &str, role: &str) {
    conn.execute(
        "INSERT INTO _permissions (id, user_id, collection, role) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![uuid::Uuid::new_v4().to_string(), user_id, collection, role],
    )
    .unwrap();
}

fn add_collection(conn: &rusqlite::Connection, name: &str, list_rule: &str) {
    open_base_core::db::insert_collection(conn, name, "{}").unwrap();
    open_base_core::db::update_collection_rules(
        conn,
        name,
        &open_base_core::models::CollectionRules {
            list_rule: list_rule.to_string(),
            ..Default::default()
        },
    )
    .unwrap();
}

fn consumer(
    sender: mpsc::UnboundedSender<Message>,
    subs: std::collections::HashMap<String, Option<String>>,
    auth: Option<WSAuth>,
) -> WSConsumer {
    let consumer = WSConsumer::new(sender, auth);
    *consumer.subs.lock().unwrap() = subs;
    consumer
}

async fn broadcast_for_test(
    hub: &std::sync::Arc<RwLock<WSHub>>,
    conn: &rusqlite::Connection,
    collection: &str,
    action: &str,
    record: &Value,
    old_record: Option<&Value>,
) -> usize {
    let subscribers = subscription_snapshot(hub, collection).await;
    broadcast_record_change(&subscribers, conn, collection, action, record, old_record)
}

mod tests_1;
mod tests_2;
mod tests_3;
