//! Collection-scoped broadcast helpers for the WS hub.

use axum::extract::ws::Message;
use serde_json::Value;
use tokio::sync::RwLock;

use super::{SUB_ALL, WSAuth, WSHub};
use crate::rbac;

/// Sends `payload` (a JSON value) to every client subscribed to `collection`
/// or to `*`. Returns the number of clients that received it.
///
/// This low-level helper performs no authorization. It is intended for tests
/// and non-record control frames; record writes must use
/// [`broadcast_record_change`], which enforces authz per recipient.
pub async fn broadcast_to_collection(
    hub: &RwLock<WSHub>,
    collection: &str,
    payload: &Value,
) -> usize {
    let text = payload.to_string();
    let msg = Message::Text(text.into());
    let hub = hub.read().await;
    let mut sent = 0;
    for client in hub.clients.values() {
        let subs = client.subs.lock().unwrap_or_else(|e| e.into_inner());
        if (subs.contains_key(SUB_ALL) || subs.contains_key(collection))
            && client.sender.send(msg.clone()).is_ok()
        {
            sent += 1;
        }
    }
    sent
}

/// Rebuilds the filter-eval view from a serialized `Record` (`{id, data,
/// created_at, updated_at}`): merges `data` keys to top level and exposes
/// `created`/`updated` aliases — same shape as `db::record_view`.
fn eval_view(record: &Value) -> Value {
    let mut view = serde_json::Map::new();
    if let Some(obj) = record.as_object() {
        for (k, v) in obj {
            if k != "data" {
                view.insert(k.clone(), v.clone());
            }
        }
        if let Some(data) = obj.get("data").and_then(Value::as_object) {
            for (k, v) in data {
                view.insert(k.clone(), v.clone());
            }
        }
    }
    if let Some(c) = record.get("created_at").and_then(Value::as_str) {
        view.insert("created".into(), Value::String(c.to_string()));
    }
    if let Some(u) = record.get("updated_at").and_then(Value::as_str) {
        view.insert("updated".into(), Value::String(u.to_string()));
    }
    Value::Object(view)
}

fn subscription_filter_matches(filter: Option<&str>, view: &Value, auth: Option<&Value>) -> bool {
    match filter {
        None => true,
        Some(filter) => {
            let auth_ctx = auth.cloned().unwrap_or(Value::Null);
            open_base_core::filter::eval(filter, view, &auth_ctx).unwrap_or(false)
        }
    }
}

fn record_visible_to_client(
    conn: &rusqlite::Connection,
    collection: Option<&open_base_core::models::Collection>,
    collection_name: &str,
    view: &Value,
    auth: &WSAuth,
) -> bool {
    let Some(collection) = collection else {
        // `_flags` is an internal virtual collection without a `_collections`
        // row. It is not secret, but still requires an authenticated realtime
        // connection. Missing/unknown collections do not fall open.
        return collection_name == "_flags";
    };
    if !auth.session_id.is_empty()
        && !open_base_core::db::auth_session_active(conn, &auth.session_id).unwrap_or(false)
    {
        return false;
    }
    if rbac::require_role(conn, &auth.user_id, collection_name, "viewer").is_err() {
        return false;
    }
    let rule = if collection.list_rule.trim().is_empty() {
        collection.view_rule.trim()
    } else {
        collection.list_rule.trim()
    };
    if rule.is_empty() || rbac::is_admin(conn, &auth.user_id, collection_name).unwrap_or(false) {
        return true;
    }
    open_base_core::filter::eval(rule, view, &auth.ctx).unwrap_or(false)
}

pub struct SubscriberSnapshot {
    pub sender: tokio::sync::mpsc::UnboundedSender<Message>,
    pub filter: Option<String>,
    pub auth: WSAuth,
}

/// Clones the subscribed senders/auth contexts for `collection`. This is the
/// only async step; authorization and delivery are then performed
/// synchronously so the non-`Sync` SQLite connection never crosses an await.
pub async fn subscription_snapshot(
    hub: &RwLock<WSHub>,
    collection: &str,
) -> Vec<SubscriberSnapshot> {
    let hub = hub.read().await;
    hub.clients
        .values()
        .filter_map(|client| {
            let filter = {
                let subs = client.subs.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(filter) = subs.get(SUB_ALL) {
                    filter.clone()
                } else {
                    subs.get(collection)?.clone()
                }
            };
            let auth = client
                .auth
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone()?;
            Some(SubscriberSnapshot {
                sender: client.sender.clone(),
                filter,
                auth,
            })
        })
        .collect()
}

/// Applies schema field `read_rule`s to a serialized record payload for one
/// realtime recipient. Protected fields are removed rather than nulled so the
/// wire payload cannot leak their values.
fn mask_record_for_client(
    conn: &rusqlite::Connection,
    collection: Option<&open_base_core::models::Collection>,
    record: &Value,
    auth: &WSAuth,
) -> Value {
    let mut masked = record.clone();
    let Some(collection) = collection else {
        return masked;
    };
    if collection.schema.is_empty()
        || collection.schema == "{}"
        || rbac::is_admin(conn, &auth.user_id, &collection.name).unwrap_or(false)
    {
        return masked;
    }
    let Ok(fields) = open_base_core::db::parse_schema_fields(&collection.schema) else {
        return masked;
    };
    if fields.iter().all(|f| f.read_rule.trim().is_empty()) {
        return masked;
    }
    let view = eval_view(record);
    for field in fields {
        if field.read_rule.trim().is_empty() {
            continue;
        }
        let allowed =
            open_base_core::filter::eval(&field.read_rule, &view, &auth.ctx).unwrap_or(false);
        if !allowed {
            if let Some(data) = masked.get_mut("data").and_then(Value::as_object_mut) {
                data.remove(&field.name);
            }
            if let Some(obj) = masked.as_object_mut() {
                obj.remove(&field.name);
            }
        }
    }
    masked
}

/// Broadcasts a record-change event (`create`/`update`/`delete`) honoring:
///
/// - authenticated socket identity
/// - per-collection `viewer` RBAC permission
/// - the collection list/view rule evaluated per recipient
/// - per-subscription `filter` expressions, with `@request.auth` populated
///
/// Returns the number of authorized clients that received the event.
pub fn broadcast_record_change(
    subscribers: &[SubscriberSnapshot],
    conn: &rusqlite::Connection,
    collection: &str,
    action: &str,
    record: &Value,
    old_record: Option<&Value>,
) -> usize {
    let mut payload = serde_json::json!({
        "type": "record",
        "action": action,
        "collection": collection,
        "record": record,
    });
    if let Some(old) = old_record {
        payload["oldRecord"] = old.clone();
    }
    let view = eval_view(record);
    let old_view = old_record.map(eval_view);
    let collection_model = open_base_core::db::get_collection(conn, collection)
        .ok()
        .flatten();
    let mut sent = 0;
    for client in subscribers {
        if !subscription_filter_matches(client.filter.as_deref(), &view, Some(&client.auth.ctx)) {
            continue;
        }
        if !record_visible_to_client(
            conn,
            collection_model.as_ref(),
            collection,
            &view,
            &client.auth,
        ) {
            continue;
        }
        if let Some(old_view) = &old_view
            && !record_visible_to_client(
                conn,
                collection_model.as_ref(),
                collection,
                old_view,
                &client.auth,
            )
        {
            continue;
        }
        let mut per_client = payload.clone();
        per_client["record"] =
            mask_record_for_client(conn, collection_model.as_ref(), record, &client.auth);
        if let Some(old) = old_record {
            per_client["oldRecord"] =
                mask_record_for_client(conn, collection_model.as_ref(), old, &client.auth);
        }
        if client
            .sender
            .send(Message::Text(per_client.to_string().into()))
            .is_ok()
        {
            sent += 1;
        }
    }
    sent
}

/// Broadcasts a record-change event to authorized subscribers (no `oldRecord`).
pub fn broadcast_record(
    subscribers: &[SubscriberSnapshot],
    conn: &rusqlite::Connection,
    collection: &str,
    action: &str,
    record: &Value,
) -> usize {
    broadcast_record_change(subscribers, conn, collection, action, record, None)
}
