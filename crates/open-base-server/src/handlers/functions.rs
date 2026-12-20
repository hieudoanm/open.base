//! Edge functions: JS source stored in `_functions`, executed by the
//! embedded QuickJS runtime (`crate::js`). CRUD is admin-only; invocation
//! is open but receives the caller's auth context when a token is sent.

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use serde_json::{Value, json};

use super::*;
use crate::auth;

async fn conn(
    state: &AppState,
) -> std::result::Result<deadpool::managed::Object<db::ConnectionManager>, AppError> {
    state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
}

async fn require_admin(state: &AppState, headers: &HeaderMap) -> std::result::Result<(), AppError> {
    let claims = extract_claims(headers)?;
    let conn = conn(state).await?;
    rbac::require_role(&conn, &claims.user_id, "*", "admin")
}

/// GET /api/functions — list stored functions (admin).
pub async fn list_functions(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
) -> std::result::Result<Json<Vec<Function>>, AppError> {
    require_admin(&state, &headers).await?;
    let conn = conn(&state).await?;
    Ok(Json(db::list_functions(&conn)?))
}

/// POST /api/functions — create or replace a function (admin).
pub async fn upsert_function(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Json(req): Json<UpsertFunctionRequest>,
) -> std::result::Result<Json<Function>, AppError> {
    require_admin(&state, &headers).await?;
    if req.name.is_empty() || req.code.trim().is_empty() {
        return Err(AppError::BadRequest("name and code are required".into()));
    }
    if !matches!(
        req.invocation_policy.as_str(),
        "public" | "authenticated" | "admin"
    ) {
        return Err(AppError::BadRequest(
            "invocation_policy must be public, authenticated or admin".into(),
        ));
    }
    let conn = conn(&state).await?;
    Ok(Json(db::upsert_function(&conn, &req)?))
}

/// DELETE /api/functions/{name} — remove a function (admin).
pub async fn delete_function(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(name): Path<String>,
) -> std::result::Result<StatusCode, AppError> {
    require_admin(&state, &headers).await?;
    let conn = conn(&state).await?;
    if !db::delete_function(&conn, &name)? {
        return Err(AppError::NotFound("function not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

fn optional_claims(headers: &HeaderMap) -> Option<auth::Claims> {
    headers
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .and_then(|t| auth::validate_token(t).ok())
}

fn authorize_invocation(
    conn: &rusqlite::Connection,
    func: &Function,
    claims: Option<&auth::Claims>,
) -> std::result::Result<(), AppError> {
    match func.invocation_policy.as_str() {
        "public" => Ok(()),
        "authenticated" => {
            if claims.is_some() {
                Ok(())
            } else {
                Err(AppError::Unauthorized("authentication required".into()))
            }
        }
        "admin" => {
            let claims =
                claims.ok_or_else(|| AppError::Unauthorized("authentication required".into()))?;
            rbac::require_role(conn, &claims.user_id, "*", "admin")
        }
        other => Err(AppError::Internal(format!(
            "invalid function invocation policy '{other}'"
        ))),
    }
}

fn function_host(state: &AppState, func: &Function) -> crate::js::FunctionHost {
    crate::js::FunctionHost {
        db_path: state.db.manager().path.clone(),
        storage_dir: state.storage_dir.clone(),
        cache: state.cache.clone(),
        secrets_key: state.secrets_key.clone(),
        timeout: std::time::Duration::from_millis(func.timeout_ms.max(1) as u64),
        allow_fetch: func.allow_fetch,
        allow_write: func.allow_write,
        allow_secrets: func.allow_secrets,
        fetch_hosts: func.fetch_hosts.clone(),
    }
}

async fn execute_function(
    state: std::sync::Arc<AppState>,
    func: Function,
    input: Value,
    auth_ctx: Value,
) -> std::result::Result<Value, AppError> {
    let host = function_host(&state, &func);
    let code = func.code.clone();
    let payload = json!({ "input": input, "auth": auth_ctx });
    tokio::task::spawn_blocking(move || crate::js::run_with_host(&code, &payload, Some(host)))
        .await
        .map_err(|e| AppError::Internal(format!("function task: {e}")))?
}

fn error_text(err: &AppError) -> String {
    match err {
        AppError::BadRequest(e)
        | AppError::Unauthorized(e)
        | AppError::Forbidden(e)
        | AppError::NotFound(e)
        | AppError::Conflict(e)
        | AppError::Internal(e) => e.clone(),
    }
}

/// POST /api/functions/{name} — invoke a function synchronously.
/// Body: `{ "input": <any JSON> }`. Access is controlled by the function's
/// `invocation_policy` (`public`, `authenticated` or `admin`).
pub async fn invoke_function(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(name): Path<String>,
    Json(req): Json<InvokeFunctionRequest>,
) -> std::result::Result<Json<Value>, AppError> {
    let conn = conn(&state).await?;
    let func = db::get_function(&conn, &name)?
        .ok_or_else(|| AppError::NotFound("function not found".into()))?;
    let claims = optional_claims(&headers);
    authorize_invocation(&conn, &func, claims.as_ref())?;

    let auth_ctx = claims
        .as_ref()
        .map(|c| json!({ "user_id": c.user_id, "email": c.email }))
        .unwrap_or(Value::Null);
    let user_id = claims
        .as_ref()
        .map(|c| c.user_id.clone())
        .unwrap_or_default();
    let started = std::time::Instant::now();
    let result = execute_function(state, func, req.input.clone(), auth_ctx).await;
    let duration = started.elapsed().as_millis() as i64;
    let (status, result_text, error) = match &result {
        Ok(value) => (
            "success",
            serde_json::to_string(value).unwrap_or_default(),
            String::new(),
        ),
        Err(err) => ("error", String::new(), error_text(err)),
    };
    let _ = db::insert_function_log(
        &conn,
        &uuid::Uuid::new_v4().to_string().replace('-', ""),
        &name,
        status,
        &req.input.to_string(),
        &result_text,
        &error,
        duration,
        &user_id,
    );
    Ok(Json(json!({ "result": result? })))
}

/// POST /api/functions/{name}/async — enqueue execution and return an
/// invocation id immediately. Completion is recorded in function logs.
pub async fn invoke_function_async(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(name): Path<String>,
    Json(req): Json<InvokeFunctionRequest>,
) -> std::result::Result<(StatusCode, Json<Value>), AppError> {
    let conn = conn(&state).await?;
    let func = db::get_function(&conn, &name)?
        .ok_or_else(|| AppError::NotFound("function not found".into()))?;
    let claims = optional_claims(&headers);
    authorize_invocation(&conn, &func, claims.as_ref())?;
    let invocation_id = uuid::Uuid::new_v4().to_string().replace('-', "");
    let user_id = claims
        .as_ref()
        .map(|c| c.user_id.clone())
        .unwrap_or_default();
    db::insert_function_log(
        &conn,
        &invocation_id,
        &name,
        "running",
        &req.input.to_string(),
        "",
        "",
        0,
        &user_id,
    )?;
    let auth_ctx = claims
        .as_ref()
        .map(|c| json!({ "user_id": c.user_id, "email": c.email }))
        .unwrap_or(Value::Null);
    let task_state = state.clone();
    let task_id = invocation_id.clone();
    tokio::spawn(async move {
        let started = std::time::Instant::now();
        let result = execute_function(task_state.clone(), func, req.input, auth_ctx).await;
        let duration = started.elapsed().as_millis() as i64;
        let (status, result_text, error) = match &result {
            Ok(value) => (
                "success",
                serde_json::to_string(value).unwrap_or_default(),
                String::new(),
            ),
            Err(err) => ("error", String::new(), error_text(err)),
        };
        if let Ok(conn) = task_state.db.get().await {
            let _ =
                db::update_function_log(&conn, &task_id, status, &result_text, &error, duration);
        }
    });
    Ok((
        StatusCode::ACCEPTED,
        Json(json!({"id": invocation_id, "status": "running"})),
    ))
}

/// GET /api/functions/{name}/logs — recent execution logs (admin).
pub async fn list_function_logs(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(name): Path<String>,
) -> std::result::Result<Json<Vec<FunctionLog>>, AppError> {
    require_admin(&state, &headers).await?;
    let conn = conn(&state).await?;
    Ok(Json(db::list_function_logs(&conn, &name, 100)?))
}

/// GET /api/function-invocations/{id} — poll one async invocation (admin or caller).
pub async fn get_function_invocation(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path(id): Path<String>,
) -> std::result::Result<Json<FunctionLog>, AppError> {
    let claims = extract_claims(&headers)?;
    let conn = conn(&state).await?;
    let log = db::get_function_log(&conn, &id)?
        .ok_or_else(|| AppError::NotFound("invocation not found".into()))?;
    if log.user_id != claims.user_id {
        rbac::require_role(&conn, &claims.user_id, "*", "admin")?;
    }
    Ok(Json(log))
}
