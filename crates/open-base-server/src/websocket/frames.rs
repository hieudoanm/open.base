//! Client-frame handling: authentication, authorized collection subscriptions,
//! presence channels, and channel broadcast frames.

use std::sync::Arc;

use axum::extract::ws::Message;
use serde_json::{Value, json};
use tokio::sync::RwLock;

use super::{SUB_ALL, WSHub, auth_from_token};
use crate::rbac;
use open_base_core::db;

fn send_json(hub: &RwLock<WSHub>, id: &str, value: Value) {
    let hub = hub.blocking_read();
    if let Some(client) = hub.clients.get(id) {
        let _ = client.sender.send(Message::Text(value.to_string().into()));
    }
}

fn send_error(hub: &RwLock<WSHub>, id: &str, action: &str, error: &str) {
    send_json(
        hub,
        id,
        json!({ "type": "error", "action": action, "error": error }),
    );
}

fn client_auth(hub: &RwLock<WSHub>, id: &str) -> Option<super::WSAuth> {
    let hub = hub.blocking_read();
    hub.clients.get(id).and_then(|client| {
        client
            .auth
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    })
}

fn private_channel_allowed(channel: &str, auth: Option<&super::WSAuth>) -> bool {
    !channel.starts_with("private:") || auth.is_some()
}

/// Handles client frames:
/// - `{"action":"auth","token":"..."}`
/// - `{"action":"subscribe"|"unsubscribe","collection":"name","filter":"..."}`
/// - `{"action":"presence_join"|"presence_leave"|"presence","channel":"c","state":{...}}`
/// - `{"action":"broadcast","channel":"c","data":{...}}`
///
/// Channels prefixed with `private:` require an authenticated socket. Record
/// subscriptions require the user to have at least `viewer` permission on the
/// collection; row-level rules are enforced again when events are broadcast.
pub fn handle_client_frame(id: &str, text: &str, hub: &RwLock<WSHub>, conn: &rusqlite::Connection) {
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return;
    };
    let Some(action) = v.get("action").and_then(|a| a.as_str()) else {
        return;
    };
    match action {
        "auth" => {
            let Some(token) = v.get("token").and_then(|t| t.as_str()) else {
                send_error(hub, id, action, "token is required");
                return;
            };
            if let Some(auth) = auth_from_token(conn, token) {
                let hub_guard = hub.blocking_read();
                if let Some(client) = hub_guard.clients.get(id) {
                    *client.auth.lock().unwrap_or_else(|e| e.into_inner()) = Some(auth);
                }
                drop(hub_guard);
                send_json(hub, id, json!({ "type": "auth", "status": "ok" }));
            } else {
                send_error(hub, id, action, "invalid token");
            }
        }
        "subscribe" | "unsubscribe" => {
            let collection = v
                .get("collection")
                .and_then(|c| c.as_str())
                .unwrap_or(SUB_ALL)
                .to_string();
            if action == "subscribe" {
                let Some(_auth) = client_auth(hub, id) else {
                    send_error(hub, id, action, "authentication required");
                    return;
                };
                if collection != SUB_ALL {
                    let exists = db::get_collection(conn, &collection)
                        .ok()
                        .flatten()
                        .is_some();
                    if !exists {
                        send_error(hub, id, action, "collection not found");
                        return;
                    }
                    let auth = client_auth(hub, id).expect("auth checked above");
                    if rbac::require_role(conn, &auth.user_id, &collection, "viewer").is_err() {
                        send_error(hub, id, action, "insufficient permissions");
                        return;
                    }
                }
            }

            let hub_guard = hub.blocking_read();
            if let Some(client) = hub_guard.clients.get(id) {
                let mut subs = client.subs.lock().unwrap_or_else(|e| e.into_inner());
                if action == "subscribe" {
                    let filter = v
                        .get("filter")
                        .and_then(|f| f.as_str())
                        .map(str::trim)
                        .filter(|f| !f.is_empty())
                        .map(str::to_string);
                    // Reject syntactically invalid filters up front.
                    if filter
                        .as_deref()
                        .is_some_and(|f| open_base_core::filter::compile(f).is_err())
                    {
                        drop(subs);
                        drop(hub_guard);
                        send_error(hub, id, action, "invalid filter");
                        return;
                    }
                    subs.insert(collection.clone(), filter);
                } else {
                    subs.remove(&collection);
                }
            }
            drop(hub_guard);
            send_json(
                hub,
                id,
                json!({ "type": action, "collection": collection, "status": "ok" }),
            );
        }
        "presence_join" | "presence_leave" | "presence" => {
            let Some(channel) = v.get("channel").and_then(|c| c.as_str()) else {
                return;
            };
            let auth = client_auth(hub, id);
            if !private_channel_allowed(channel, auth.as_ref()) {
                send_error(
                    hub,
                    id,
                    action,
                    "authentication required for private channel",
                );
                return;
            }
            presence_action(id, action, channel, v.get("state").cloned(), hub);
        }
        "broadcast" => {
            let Some(channel) = v.get("channel").and_then(|c| c.as_str()) else {
                send_error(hub, id, action, "channel is required");
                return;
            };
            let auth = client_auth(hub, id);
            if !private_channel_allowed(channel, auth.as_ref()) {
                send_error(
                    hub,
                    id,
                    action,
                    "authentication required for private channel",
                );
                return;
            }
            let data = v.get("data").cloned().unwrap_or(Value::Null);
            broadcast_channel_frame(id, channel, data, hub);
        }
        _ => {}
    }
}

fn presence_action(
    id: &str,
    action: &str,
    channel: &str,
    state: Option<Value>,
    hub: &RwLock<WSHub>,
) {
    let mut hub = hub.blocking_write();
    let event_action = match action {
        "presence_join" => {
            hub.presence
                .entry(channel.to_string())
                .or_default()
                .insert(id.to_string(), state.clone().unwrap_or(Value::Null));
            "join"
        }
        "presence_leave" => {
            if let Some(members) = hub.presence.get_mut(channel) {
                members.remove(id);
                if members.is_empty() {
                    hub.presence.remove(channel);
                }
            }
            "leave"
        }
        _ => {
            // "presence" state update — upserts membership (auto-join).
            hub.presence
                .entry(channel.to_string())
                .or_default()
                .insert(id.to_string(), state.clone().unwrap_or(Value::Null));
            "state"
        }
    };
    // Broadcast to all channel members.
    let members: Vec<String> = hub
        .presence
        .get(channel)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    let event = serde_json::json!({
        "type": "presence",
        "action": event_action,
        "channel": channel,
        "client": id,
        "state": state,
    });
    let msg = Message::Text(event.to_string().into());
    for client_id in members {
        if let Some(client) = hub.clients.get(&client_id) {
            let _ = client.sender.send(msg.clone());
        }
    }
}

fn broadcast_channel_frame(id: &str, channel: &str, data: Value, hub: &RwLock<WSHub>) {
    let guard = hub.blocking_read();
    let members: Vec<String> = guard
        .presence
        .get(channel)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    if !members.iter().any(|member| member == id) {
        drop(guard);
        send_error(hub, id, "broadcast", "join the channel before broadcasting");
        return;
    }
    let event = serde_json::json!({
        "type": "broadcast",
        "channel": channel,
        "client": id,
        "data": data,
    });
    let msg = Message::Text(event.to_string().into());
    let mut sent = 0;
    for client_id in members {
        if let Some(client) = guard.clients.get(&client_id)
            && client.sender.send(msg.clone()).is_ok()
        {
            sent += 1;
        }
    }
    if sent == 0 {
        drop(guard);
        send_error(
            hub,
            id,
            "broadcast",
            "no channel members received the message",
        );
    }
}

/// Removes a disconnected client from every presence channel and broadcasts
/// `leave` events. Called once when the socket closes.
pub async fn presence_leave_all(hub: &Arc<RwLock<WSHub>>, id: &str) {
    let channels: Vec<String> = {
        let mut hub = hub.write().await;
        let mut out = Vec::new();
        for (channel, members) in hub.presence.iter_mut() {
            if members.remove(id).is_some() {
                out.push(channel.clone());
            }
        }
        hub.presence.retain(|_, m| !m.is_empty());
        out
    };
    for channel in channels {
        let event = serde_json::json!({
            "type": "presence",
            "action": "leave",
            "channel": channel,
            "client": id,
        });
        let msg = Message::Text(event.to_string().into());
        let hub = hub.read().await;
        let members: Vec<String> = hub
            .presence
            .get(&channel)
            .map(|m| m.keys().cloned().collect())
            .unwrap_or_default();
        for client_id in members {
            if let Some(client) = hub.clients.get(&client_id) {
                let _ = client.sender.send(msg.clone());
            }
        }
    }
}
