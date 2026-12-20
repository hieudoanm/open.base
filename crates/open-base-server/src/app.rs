//! Router assembly, embedded admin dashboard and server bootstrap.
//!
//! `app` builds the axum `Router`; `serve_http` opens the database pool,
//! runs migrations, wires every feature hub and starts listening.

mod assets;
use crate::handlers;
use axum::middleware;
mod routes;
mod serve;

pub use routes::app;
pub use serve::serve_http;

async fn log_request(
    request: axum::http::Request<axum::body::Body>,
    next: middleware::Next,
) -> impl axum::response::IntoResponse {
    let method = request.method().clone();
    let uri = request.uri().to_string();
    let remote = request
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .to_string();
    let start = std::time::Instant::now();
    let response = next.run(request).await;
    let duration = start.elapsed();
    println!("{method} {uri} {remote} {:?}", duration);
    response
}

/// Rejects access JWTs whose embedded server-side session was revoked or has
/// expired. Legacy tokens without a session id pass through unchanged; route
/// handlers still perform normal JWT validation and authorization.
pub(crate) async fn validate_auth_session(
    axum::extract::State(state): axum::extract::State<std::sync::Arc<handlers::AppState>>,
    mut request: axum::http::Request<axum::body::Body>,
    next: middleware::Next,
) -> Result<axum::response::Response, open_base_core::models::AppError> {
    if let Ok(token) = handlers::extract_token(request.headers()) {
        if token.starts_with("obk_") {
            let conn = state
                .db
                .get()
                .await
                .map_err(|e| open_base_core::models::AppError::Internal(e.to_string()))?;
            let key = open_base_core::db::validate_api_key(&conn, &token)?.ok_or_else(|| {
                open_base_core::models::AppError::Unauthorized("invalid api key".into())
            })?;
            let required =
                crate::api_keys::required_scope(request.method().as_str(), request.uri().path());
            if !crate::api_keys::scope_allows(&key.scopes, required) {
                return Err(open_base_core::models::AppError::Forbidden(format!(
                    "api key missing required scope '{required}'"
                )));
            }
            let user = open_base_core::db::get_user(&conn, &key.user_id)?.ok_or_else(|| {
                open_base_core::models::AppError::Unauthorized("api key user not found".into())
            })?;
            let jwt = crate::auth::issue_token_for_session(
                &user.id,
                &user.email,
                &format!("apikey:{}", key.id),
            )?;
            request.headers_mut().insert(
                axum::http::header::AUTHORIZATION,
                axum::http::HeaderValue::from_str(&format!("Bearer {jwt}"))
                    .map_err(|e| open_base_core::models::AppError::Internal(e.to_string()))?,
            );
            return Ok(next.run(request).await);
        }
        if let Ok(claims) = crate::auth::validate_token(&token)
            && !claims.session_id.is_empty()
            && !claims.session_id.starts_with("apikey:")
        {
            let conn = state
                .db
                .get()
                .await
                .map_err(|e| open_base_core::models::AppError::Internal(e.to_string()))?;
            if !open_base_core::db::auth_session_active(&conn, &claims.session_id)? {
                return Err(open_base_core::models::AppError::Unauthorized(
                    "session revoked or expired".into(),
                ));
            }
        }
    }
    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests;
