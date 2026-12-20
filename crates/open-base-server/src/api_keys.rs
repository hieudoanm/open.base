//! Scoped machine API-key endpoints and authorization helpers.

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};

use crate::handlers::{AppState, extract_claims};
use open_base_core::db;
use open_base_core::models::*;

fn reject_machine_key_management(
    claims: &crate::auth::Claims,
) -> std::result::Result<(), AppError> {
    if claims.session_id.starts_with("apikey:") {
        return Err(AppError::Forbidden(
            "api keys cannot manage api keys".into(),
        ));
    }
    Ok(())
}

pub async fn create_api_key(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Json(req): Json<CreateApiKeyRequest>,
) -> std::result::Result<(StatusCode, Json<CreatedApiKey>), AppError> {
    let claims = extract_claims(&headers)?;
    reject_machine_key_management(&claims)?;
    let scopes = if req.scopes.is_empty() {
        vec!["*".to_string()]
    } else {
        req.scopes
    };
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let (key, plaintext) = db::create_api_key(
        &conn,
        &claims.user_id,
        &req.name,
        &scopes,
        req.expires_in_days,
    )?;
    Ok((StatusCode::CREATED, Json(CreatedApiKey { key, plaintext })))
}

pub async fn list_api_keys(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
) -> std::result::Result<Json<Vec<ApiKey>>, AppError> {
    let claims = extract_claims(&headers)?;
    reject_machine_key_management(&claims)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(db::list_api_keys(&conn, &claims.user_id)?))
}

pub async fn revoke_api_key(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(id): Path<String>,
) -> std::result::Result<StatusCode, AppError> {
    let claims = extract_claims(&headers)?;
    reject_machine_key_management(&claims)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    if !db::revoke_api_key(&conn, &id, &claims.user_id)? {
        return Err(AppError::NotFound("api key not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Maps an HTTP request to the API-key scope it needs. Keys still execute as
/// their owning user afterwards, so normal RBAC/record rules remain enforced.
pub fn required_scope(method: &str, path: &str) -> &'static str {
    let read = matches!(method, "GET" | "HEAD" | "OPTIONS");
    let suffix = if read { "read" } else { "write" };
    if path.contains("/records") {
        return if read {
            "records:read"
        } else {
            "records:write"
        };
    }
    if path.starts_with("/api/collections") {
        return if read {
            "collections:read"
        } else {
            "collections:write"
        };
    }
    if path.starts_with("/api/buckets") {
        return if read { "files:read" } else { "files:write" };
    }
    if path.starts_with("/api/cache") {
        return if read { "cache:read" } else { "cache:write" };
    }
    if path.starts_with("/api/functions/") && method == "POST" {
        return "functions:invoke";
    }
    if path.starts_with("/api/functions") {
        return if read {
            "functions:read"
        } else {
            "functions:write"
        };
    }
    let _ = suffix;
    "admin"
}

pub fn scope_allows(granted: &[String], required: &str) -> bool {
    granted.iter().any(|scope| {
        if scope == "*" || scope == required {
            return true;
        }
        if required == "admin" && scope == "admin" {
            return true;
        }
        if let Some((category, action)) = required.split_once(':')
            && (scope == &format!("{category}:*") || scope == action)
        {
            return true;
        }
        false
    })
}
