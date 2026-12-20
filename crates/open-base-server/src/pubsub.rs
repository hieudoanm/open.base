use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use axum::response::sse::{Event, Sse};
use tokio::sync::RwLock;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::UnboundedReceiverStream;
use uuid::Uuid;

use crate::handlers::AppState;
use open_base_core::db;
use open_base_core::models::{AppError, PubSubMessage};

pub struct SSEClient {
    pub sender: tokio::sync::mpsc::UnboundedSender<String>,
    pub topic_id: String,
}

pub struct SSEHub {
    pub clients: HashMap<String, SSEClient>,
}

pub fn new_pubsub_hub() -> Arc<RwLock<SSEHub>> {
    Arc::new(RwLock::new(SSEHub {
        clients: HashMap::new(),
    }))
}

pub async fn broadcast_pubsub(state: &Arc<AppState>, msg: &PubSubMessage) {
    let json = serde_json::to_string(msg).unwrap_or_default();
    let mut hub = state.pubsub_hub.write().await;
    hub.clients.retain(|_, client| {
        client.topic_id != msg.topic_id || client.sender.send(json.clone()).is_ok()
    });
}

pub async fn handle_pubsub_stream(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    crate::handlers::extract_claims(&headers)?;
    let topic = {
        let conn = state
            .db
            .get()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        db::get_pubsub_topic_by_name(&conn, &name)?
            .ok_or_else(|| AppError::NotFound("topic not found".into()))?
    };
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    let id = Uuid::new_v4().to_string().replace('-', "");

    state.pubsub_hub.write().await.clients.insert(
        id.clone(),
        SSEClient {
            sender: tx,
            topic_id: topic.id,
        },
    );

    let hub = state.pubsub_hub.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(3600)).await;
        hub.write().await.clients.remove(&id);
    });

    let stream = UnboundedReceiverStream::new(rx)
        .map(|msg| Ok::<Event, Infallible>(Event::default().data(msg)));

    Ok(Sse::new(stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(30))
            .text("keep-alive"),
    ))
}

#[cfg(test)]
mod tests;
