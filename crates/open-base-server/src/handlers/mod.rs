use std::path::PathBuf;

use axum::{
    Json,
    body::Body,
    extract::ws::Message,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::auth;
use crate::notification;
use crate::openapi;
use crate::pubsub;
use crate::rbac;
use crate::secrets;
use crate::webhook;
use crate::websocket;
use open_base_core::db;
use open_base_core::models::*;

pub mod collections;
pub use collections::*;
pub mod records;
pub use records::*;
pub mod records_item;
pub use records_item::*;
pub mod buckets;
pub use buckets::*;
pub mod auth_users;
pub use auth_users::*;
pub mod auth_otp;
pub use auth_otp::*;
pub mod admin_users;
pub use admin_users::*;
pub mod oauth;
pub use oauth::*;
pub mod mfa;
pub(crate) mod oauth_config;
pub use mfa::*;
pub mod settings;
pub use settings::*;
pub mod batch;
pub use batch::*;
pub mod expand;
pub use expand::*;
pub mod field_access;
pub use field_access::*;
pub mod files_access;
pub use files_access::*;
pub mod files_upload;
pub use files_upload::*;
pub mod upload_sessions;
pub use upload_sessions::*;
pub mod files;
pub mod functions;
pub use files::*;
pub use functions::*;
pub mod flags;
pub use flags::*;
pub mod webhooks;
pub use webhooks::*;
pub mod secrets_admin;
pub use secrets_admin::*;
pub mod ws;
pub use ws::*;
pub mod cache;
pub use cache::*;
pub mod cache_ops;
pub use cache_ops::*;
pub mod notifications;
pub use notifications::*;
pub mod logs;
pub use logs::*;
pub mod pubsub_admin;
pub use pubsub_admin::*;
pub mod cron;
pub use cron::*;
pub async fn get_openapi_json() -> impl axum::response::IntoResponse {
    let spec = openapi::build_openapi_json();
    let json_str = serde_json::to_string_pretty(&spec).unwrap_or_default();
    axum::response::Response::builder()
        .header("Content-Type", "application/json")
        .body(Body::from(json_str))
        .unwrap()
}

pub async fn get_swagger_ui() -> impl axum::response::IntoResponse {
    axum::response::Response::builder()
        .header("Content-Type", "text/html; charset=utf-8")
        .body(Body::from(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <title>OpenBase Server API – Swagger UI</title>
  <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui.css">
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>
    SwaggerUIBundle({ url: '/api/openapi.json', dom_id: '#swagger-ui' });
  </script>
</body>
</html>"#,
        ))
        .unwrap()
}

pub struct AppState {
    pub db: deadpool::managed::Pool<db::ConnectionManager>,
    pub storage_dir: PathBuf,
    pub http_client: reqwest::Client,
    pub secrets_key: Vec<u8>,
    pub ws_hub: std::sync::Arc<tokio::sync::RwLock<websocket::WSHub>>,
    pub cache: std::sync::Arc<open_base_kv::cache::CacheStore>,
    pub sse_hub: std::sync::Arc<tokio::sync::RwLock<crate::notification::SSEHub>>,
    pub log_hub: std::sync::Arc<tokio::sync::RwLock<crate::log::SSEHub>>,
    pub pubsub_hub: std::sync::Arc<tokio::sync::RwLock<crate::pubsub::SSEHub>>,
    pub rate_limiter: std::sync::Arc<crate::rate_limit::RateLimiter>,
}

pub(crate) fn extract_token(headers: &HeaderMap) -> std::result::Result<String, AppError> {
    let auth = headers
        .get("Authorization")
        .ok_or_else(|| AppError::Unauthorized("authorization header required".into()))?
        .to_str()
        .map_err(|_| AppError::Unauthorized("invalid authorization header".into()))?;
    let token = auth
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Unauthorized("bearer token required".into()))?;
    Ok(token.to_string())
}

pub(crate) fn extract_claims(headers: &HeaderMap) -> std::result::Result<auth::Claims, AppError> {
    let token = extract_token(headers)?;
    auth::validate_token(&token)
}

pub async fn get_health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok"}))
}

pub async fn get_backup(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
) -> std::result::Result<(HeaderMap, Vec<u8>), AppError> {
    let claims = extract_claims(&headers)?;
    {
        let conn = state
            .db
            .get()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        rbac::require_role(&conn, &claims.user_id, "*", "admin")?;
    }
    let path = std::env::temp_dir().join(format!("open-base-backup-{}.db", uuid::Uuid::new_v4()));
    {
        let conn = state
            .db
            .get()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        conn.execute("VACUUM INTO ?1", rusqlite::params![path.to_str().unwrap()])
            .map_err(|e| AppError::Internal(format!("backup: {e}")))?;
    }
    let data = tokio::fs::read(&path)
        .await
        .map_err(|e| AppError::Internal(format!("read backup: {e}")))?;
    tokio::fs::remove_file(&path).await.ok();
    let headers = axum::http::HeaderMap::from_iter([
        (
            axum::http::header::CONTENT_TYPE,
            axum::http::HeaderValue::from_static("application/octet-stream"),
        ),
        (
            axum::http::header::CONTENT_DISPOSITION,
            axum::http::HeaderValue::from_str("attachment; filename=\"open-base-backup.db\"")
                .map_err(|e| AppError::Internal(e.to_string()))?,
        ),
    ]);
    Ok((headers, data))
}

pub async fn post_register(
    State(state): State<std::sync::Arc<AppState>>,
    Json(req): Json<RegisterRequest>,
) -> std::result::Result<Json<UserResponse>, AppError> {
    if req.email.is_empty() || req.password.is_empty() {
        return Err(AppError::BadRequest(
            "email and password are required".into(),
        ));
    }
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let user = auth::register_user(&conn, &req.email, &req.password)?;
    Ok(Json(user))
}

pub async fn post_login(
    State(state): State<std::sync::Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> std::result::Result<Json<Value>, AppError> {
    if req.email.is_empty() || req.password.is_empty() {
        return Err(AppError::BadRequest(
            "email and password are required".into(),
        ));
    }
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let user = auth::verify_credentials(&conn, &req.email, &req.password)?;
    if user.mfa_enabled {
        // Password OK but MFA enrolled — client must call /api/auth/mfa/login.
        return Ok(Json(serde_json::json!({
            "mfa_required": true,
            "user": auth::user_response(&user),
        })));
    }
    let login = auth::session_login_response(&conn, &user)?;
    Ok(Json(serde_json::to_value(login).unwrap_or(Value::Null)))
}

/// POST /api/auth/anonymous — passwordless sign-in (Supabase anonymous
/// parity). Creates a user with a synthetic unique email, no password, and
/// `data.is_anonymous = true`, then returns a LoginResponse. The account can
/// later be linked to a real email + password via PATCH /api/auth/me.
pub async fn post_anonymous(
    State(state): State<std::sync::Arc<AppState>>,
) -> std::result::Result<Json<LoginResponse>, AppError> {
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let id = Uuid::new_v4().to_string().replace('-', "");
    let email = format!("anon-{}@anonymous.local", Uuid::new_v4().simple());
    db::insert_user_no_password(&conn, &id, &email)?;
    db::bootstrap_first_user_admin(&conn, &id)?;
    db::update_user_data(&conn, &id, &serde_json::json!({ "is_anonymous": true }))?;
    let user = db::get_user(&conn, &id)?
        .ok_or_else(|| AppError::Internal("anonymous user not found".into()))?;
    Ok(Json(auth::session_login_response(&conn, &user)?))
}

/// POST /api/auth/refresh — refresh-token rotation. Preferred request body:
/// `{"refresh_token":"..."}`. The old refresh token is atomically consumed and
/// a new one is returned with a fresh access JWT. For backward compatibility
/// an empty body still performs the legacy sliding renewal from the Bearer
/// access token and creates a new persistent session.
pub async fn refresh_token(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    body: axum::body::Bytes,
) -> std::result::Result<Json<LoginResponse>, AppError> {
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let req = if body.is_empty() {
        RefreshTokenRequest::default()
    } else {
        serde_json::from_slice::<RefreshTokenRequest>(&body)
            .map_err(|_| AppError::BadRequest("invalid refresh request".into()))?
    };

    if !req.refresh_token.is_empty() {
        let Some((session, rotated)) = db::rotate_refresh_token(&conn, &req.refresh_token)? else {
            return Err(AppError::Unauthorized(
                "invalid or expired refresh token".into(),
            ));
        };
        let user = db::get_user(&conn, &session.user_id)?
            .ok_or_else(|| AppError::NotFound("user not found".into()))?;
        return Ok(Json(LoginResponse {
            token: auth::issue_token_for_session(&user.id, &user.email, &session.id)?,
            user: auth::user_response(&user),
            refresh_token: Some(rotated),
            session_id: Some(session.id),
        }));
    }

    // Legacy compatibility path for clients that only carry the access JWT.
    let claims = extract_claims(&headers)?;
    let user = db::get_user(&conn, &claims.user_id)?
        .ok_or_else(|| AppError::NotFound("user not found".into()))?;
    Ok(Json(auth::session_login_response(&conn, &user)?))
}

/// GET /api/auth/sessions — list persistent sessions for the current user.
pub async fn list_auth_sessions(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
) -> std::result::Result<Json<Vec<AuthSession>>, AppError> {
    let claims = extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(db::list_auth_sessions(&conn, &claims.user_id)?))
}

/// DELETE /api/auth/sessions/{id} — revoke one session. Users may revoke
/// their own sessions; global admins may revoke any session.
pub async fn revoke_auth_session(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(id): Path<String>,
) -> std::result::Result<StatusCode, AppError> {
    let claims = extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let session = db::get_auth_session(&conn, &id)?
        .ok_or_else(|| AppError::NotFound("session not found".into()))?;
    let admin = rbac::is_admin(&conn, &claims.user_id, "*")?;
    if session.user_id != claims.user_id && !admin {
        return Err(AppError::Forbidden(
            "cannot revoke another user's session".into(),
        ));
    }
    let scope = if session.user_id == claims.user_id {
        claims.user_id.as_str()
    } else {
        ""
    };
    db::revoke_auth_session(&conn, &id, scope)?;
    Ok(StatusCode::NO_CONTENT)
}

/// POST /api/auth/logout — revoke the persistent session referenced by a
/// `refresh_token` body. Always succeeds for unknown/already-revoked tokens
/// so logout is idempotent and does not leak token validity.
pub async fn post_logout(
    State(state): State<std::sync::Arc<AppState>>,
    body: axum::body::Bytes,
) -> std::result::Result<StatusCode, AppError> {
    if body.is_empty() {
        return Ok(StatusCode::NO_CONTENT);
    }
    let req = serde_json::from_slice::<RefreshTokenRequest>(&body)
        .map_err(|_| AppError::BadRequest("invalid logout request".into()))?;
    if !req.refresh_token.is_empty() {
        let conn = state
            .db
            .get()
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        db::revoke_refresh_token(&conn, &req.refresh_token)?;
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests;
