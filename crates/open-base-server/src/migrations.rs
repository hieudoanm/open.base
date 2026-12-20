//! Versioned schema migration endpoints.

use axum::{
    Json,
    extract::{Query, State},
    http::HeaderMap,
};
use serde::Deserialize;

use crate::handlers::AppState;
use crate::{handlers, rbac};
use open_base_core::db;
use open_base_core::models::*;

#[derive(Debug, Deserialize)]
pub struct MigrationExportQuery {
    pub name: Option<String>,
}

pub(crate) async fn require_admin(
    headers: &HeaderMap,
    state: &std::sync::Arc<AppState>,
) -> std::result::Result<deadpool::managed::Object<db::ConnectionManager>, AppError> {
    let claims = handlers::extract_claims(headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rbac::require_role(&conn, &claims.user_id, "*", "admin")?;
    Ok(conn)
}

pub async fn list_applied_migrations(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
) -> std::result::Result<Json<Vec<MigrationRecord>>, AppError> {
    let conn = require_admin(&headers, &state).await?;
    Ok(Json(db::list_migrations(&conn)?))
}

pub async fn export_schema_migration(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Query(query): Query<MigrationExportQuery>,
) -> std::result::Result<Json<MigrationFile>, AppError> {
    let conn = require_admin(&headers, &state).await?;
    Ok(Json(db::export_migration(
        &conn,
        query.name.as_deref().unwrap_or("migration"),
    )?))
}

pub async fn apply_schema_migration(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Json(file): Json<MigrationFile>,
) -> std::result::Result<Json<MigrationSummary>, AppError> {
    let conn = require_admin(&headers, &state).await?;
    Ok(Json(db::apply_migration(&conn, &file)?))
}
