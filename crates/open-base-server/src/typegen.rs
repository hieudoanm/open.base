//! Generated TypeScript client types endpoint.

use axum::{Json, extract::State, http::HeaderMap};
use serde_json::json;

use crate::handlers::AppState;
use open_base_core::db;
use open_base_core::models::*;

pub async fn typescript_types(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
) -> std::result::Result<Json<serde_json::Value>, AppError> {
    let conn = crate::migrations::require_admin(&headers, &state).await?;
    let collections = db::list_collections(&conn)?;
    let typescript = open_base_core::typegen::generate_typescript(&collections)?;
    Ok(Json(json!({ "typescript": typescript })))
}
