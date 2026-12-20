//! Single-record handlers (view/update/delete with per-record rules).

use super::*;
use crate::auth::Claims;

fn record_auth_ctx(conn: &rusqlite::Connection, claims: &Claims) -> serde_json::Value {
    rbac::auth_ctx(conn, &claims.user_id, &claims.email)
}

pub async fn get_record(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((name, id)): Path<(String, String)>,
) -> std::result::Result<Json<Record>, AppError> {
    let claims = extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rbac::require_role(&conn, &claims.user_id, &name, "viewer")?;
    let collection = db::get_collection(&conn, &name)?
        .ok_or_else(|| AppError::NotFound("collection not found".into()))?;
    let rec =
        db::get_record(&conn, &name, &id)?.ok_or_else(|| AppError::NotFound("not found".into()))?;
    let auth = record_auth_ctx(&conn, &claims);
    rbac::check_record_rule(
        &conn,
        &collection,
        rbac::RuleField::View,
        &rec,
        &auth,
        &claims.user_id,
    )?;
    let mut rec = rec;
    apply_field_read_rules(
        &conn,
        &name,
        &collection.schema,
        &mut rec,
        &auth,
        &claims.user_id,
    )?;
    Ok(Json(rec))
}

pub async fn update_record(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    path: Path<(String, String)>,
    req: Json<UpdateRecordRequest>,
) -> std::result::Result<Json<Record>, AppError> {
    update_record_inner(headers, state, path, req, true).await
}

/// PUT replacement semantics: the request `data` document becomes the complete
/// stored document. PATCH ([`update_record`]) is the partial-update operation.
pub async fn replace_record(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    path: Path<(String, String)>,
    req: Json<UpdateRecordRequest>,
) -> std::result::Result<Json<Record>, AppError> {
    update_record_inner(headers, state, path, req, false).await
}

/// Recursive JSON object merge used by PATCH: objects merge key-by-key while
/// scalar, array and null values replace the existing value. This intentionally
/// differs from RFC 7386 — null is stored as null rather than deleting a key.
fn merge_json_patch(base: &mut Value, patch: &Value) {
    if let Value::Object(patch_map) = patch
        && let Value::Object(base_map) = base
    {
        for (key, value) in patch_map {
            match base_map.get_mut(key) {
                Some(existing) if existing.is_object() && value.is_object() => {
                    merge_json_patch(existing, value);
                }
                _ => {
                    base_map.insert(key.clone(), value.clone());
                }
            }
        }
        return;
    }
    *base = patch.clone();
}

async fn update_record_inner(
    headers: HeaderMap,
    state: std::sync::Arc<AppState>,
    Path((name, id)): Path<(String, String)>,
    Json(req): Json<UpdateRecordRequest>,
    partial: bool,
) -> std::result::Result<Json<Record>, AppError> {
    let claims = extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rbac::require_role(&conn, &claims.user_id, &name, "editor")?;
    let collection = db::get_collection(&conn, &name)?
        .ok_or_else(|| AppError::NotFound("collection not found".into()))?;
    let existing =
        db::get_record(&conn, &name, &id)?.ok_or_else(|| AppError::NotFound("not found".into()))?;
    let auth = record_auth_ctx(&conn, &claims);
    rbac::check_record_rule(
        &conn,
        &collection,
        rbac::RuleField::Update,
        &existing,
        &auth,
        &claims.user_id,
    )?;
    // Also evaluate the create rule against the final result so rules like
    // "status must be pending on insert" still apply to updates.
    let mut next = if partial {
        // PATCH is partial-update semantics: merge the request into the
        // existing top-level document before validation/rule evaluation.
        let mut merged = existing.data.clone();
        merge_json_patch(&mut merged, &req.data);
        merged
    } else {
        req.data.clone()
    };
    db::validate_data(&next, &collection.schema)?;
    let next_view = db::record_view(&Record {
        id: existing.id.clone(),
        data: next.clone(),
        created_at: existing.created_at.clone(),
        updated_at: existing.updated_at.clone(),
    });
    rbac::check_rule_view(
        &conn,
        &collection,
        &collection.create_rule,
        &next_view,
        &auth,
        &claims.user_id,
    )?;
    // Synchronous pre-write hook: may patch `data` or cancel.
    match webhook::run_record_hooks(
        &state,
        webhook::before_event("update"),
        &name,
        &next_view,
        &auth,
    )
    .await?
    {
        webhook::HookOutcome::Cancel => {
            return Err(AppError::BadRequest(
                "record update cancelled by hook".into(),
            ));
        }
        webhook::HookOutcome::Continue(Some(patch)) => {
            webhook::merge_data_patch(&mut next, patch);
            db::validate_data(&next, &collection.schema)?;
        }
        _ => {}
    }
    enforce_field_write_rules(
        &conn,
        &name,
        &collection.schema,
        &id,
        &next,
        Some(&existing),
        &auth,
        &claims.user_id,
    )?;
    let mut rec = db::update_record(&conn, &name, &id, &next)?;
    webhook::dispatch_event(
        &state,
        webhook::EVENT_RECORD_UPDATE,
        webhook::webhook_record_data(&name, &rec),
    );
    let subscribers = websocket::subscription_snapshot(&state.ws_hub, &name).await;
    websocket::broadcast_record_change(
        &subscribers,
        &conn,
        &name,
        "update",
        &serde_json::to_value(&rec).unwrap_or(Value::Null),
        Some(&serde_json::to_value(&existing).unwrap_or(Value::Null)),
    );
    apply_field_read_rules(
        &conn,
        &name,
        &collection.schema,
        &mut rec,
        &auth,
        &claims.user_id,
    )?;
    Ok(Json(rec))
}

pub async fn delete_record(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Path((name, id)): Path<(String, String)>,
) -> std::result::Result<StatusCode, AppError> {
    let claims = extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    rbac::require_role(&conn, &claims.user_id, &name, "editor")?;
    let collection = db::get_collection(&conn, &name)?
        .ok_or_else(|| AppError::NotFound("collection not found".into()))?;
    let rec =
        db::get_record(&conn, &name, &id)?.ok_or_else(|| AppError::NotFound("not found".into()))?;
    let auth = record_auth_ctx(&conn, &claims);
    rbac::check_record_rule(
        &conn,
        &collection,
        rbac::RuleField::Delete,
        &rec,
        &auth,
        &claims.user_id,
    )?;
    // Synchronous pre-delete hook: may cancel the operation.
    let view = db::record_view(&rec);
    if let webhook::HookOutcome::Cancel =
        webhook::run_record_hooks(&state, webhook::before_event("delete"), &name, &view, &auth)
            .await?
    {
        return Err(AppError::BadRequest(
            "record deletion cancelled by hook".into(),
        ));
    }
    webhook::dispatch_event(
        &state,
        webhook::EVENT_RECORD_DELETE,
        webhook::webhook_record_data(&name, &rec),
    );
    db::delete_record(&conn, &name, &id)?;
    let subscribers = websocket::subscription_snapshot(&state.ws_hub, &name).await;
    websocket::broadcast_record_change(
        &subscribers,
        &conn,
        &name,
        "delete",
        &serde_json::to_value(&rec).unwrap_or(Value::Null),
        Some(&serde_json::to_value(&rec).unwrap_or(Value::Null)),
    );
    Ok(StatusCode::NO_CONTENT)
}
