//! Passkeys/WebAuthn registration and passwordless authentication.

use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use webauthn_rs::prelude::*;

use crate::auth;
use crate::handlers::{AppState, extract_claims};
use open_base_core::db;
use open_base_core::models::*;

fn webauthn(conn: &rusqlite::Connection) -> std::result::Result<Webauthn, AppError> {
    let origin = db::get_setting(conn, "webauthn_rp_origin")
        .ok()
        .flatten()
        .unwrap_or_else(|| crate::mailer::app_url(conn));
    let origin_url = url::Url::parse(&origin)
        .map_err(|e| AppError::Internal(format!("invalid webauthn origin: {e}")))?;
    let rp_id = db::get_setting(conn, "webauthn_rp_id")
        .ok()
        .flatten()
        .or_else(|| origin_url.host_str().map(str::to_string))
        .ok_or_else(|| AppError::Internal("webauthn rp id unavailable".into()))?;
    WebauthnBuilder::new(&rp_id, &origin_url)
        .map_err(|e| AppError::Internal(format!("webauthn config: {e}")))?
        .build()
        .map_err(|e| AppError::Internal(format!("webauthn build: {e}")))
}

fn stable_user_uuid(user_id: &str) -> uuid::Uuid {
    if let Ok(id) = uuid::Uuid::parse_str(user_id) {
        return id;
    }
    let digest = Sha256::digest(user_id.as_bytes());
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    uuid::Uuid::from_bytes(bytes)
}

fn credential_key(id: &webauthn_rs::prelude::CredentialID) -> String {
    hex::encode(id.as_slice())
}

fn decode_passkeys(records: &[PasskeyRecord]) -> Vec<Passkey> {
    records
        .iter()
        .filter_map(|r| serde_json::from_str::<Passkey>(&r.credential).ok())
        .collect()
}

fn challenge_id() -> String {
    uuid::Uuid::new_v4().to_string().replace('-', "")
}

#[derive(Debug, Deserialize)]
pub struct PasskeyRegisterFinishRequest {
    pub challenge_id: String,
    pub credential: RegisterPublicKeyCredential,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct PasskeyLoginStartRequest {
    #[serde(default)]
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct PasskeyLoginFinishRequest {
    pub challenge_id: String,
    pub credential: PublicKeyCredential,
}

/// POST /api/auth/passkeys/register/start — authenticated registration challenge.
pub async fn passkey_register_start(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
) -> std::result::Result<Json<Value>, AppError> {
    let claims = extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let records = db::list_passkeys(&conn, &claims.user_id)?;
    let existing = decode_passkeys(&records)
        .iter()
        .map(|p| p.cred_id().clone())
        .collect::<Vec<_>>();
    let webauthn = webauthn(&conn)?;
    let (challenge, state_value) = webauthn
        .start_passkey_registration(
            stable_user_uuid(&claims.user_id),
            &claims.email,
            &claims.email,
            Some(existing),
        )
        .map_err(|e| AppError::BadRequest(format!("passkey registration start: {e}")))?;
    let id = challenge_id();
    let state_json = serde_json::to_string(&state_value)
        .map_err(|e| AppError::Internal(format!("serialize passkey challenge: {e}")))?;
    db::store_passkey_challenge(&conn, &id, &claims.user_id, "register", &state_json)?;
    Ok(Json(serde_json::json!({
        "challenge_id": id,
        "public_key": challenge.public_key,
    })))
}

/// POST /api/auth/passkeys/register/finish — verify and store a credential.
pub async fn passkey_register_finish(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
    Json(req): Json<PasskeyRegisterFinishRequest>,
) -> std::result::Result<(StatusCode, Json<PasskeyRecord>), AppError> {
    let claims = extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let (challenge_user, challenge_state) =
        db::take_passkey_challenge(&conn, &req.challenge_id, "register")?
            .ok_or_else(|| AppError::BadRequest("invalid or expired passkey challenge".into()))?;
    if challenge_user != claims.user_id {
        return Err(AppError::Forbidden(
            "passkey challenge belongs to another user".into(),
        ));
    }
    let registration_state: PasskeyRegistration = serde_json::from_str(&challenge_state)
        .map_err(|e| AppError::Internal(format!("decode passkey challenge: {e}")))?;
    let passkey = webauthn(&conn)?
        .finish_passkey_registration(&req.credential, &registration_state)
        .map_err(|e| AppError::BadRequest(format!("passkey registration failed: {e}")))?;
    let credential_json = serde_json::to_string(&passkey)
        .map_err(|e| AppError::Internal(format!("serialize passkey: {e}")))?;
    let credential_id = credential_key(passkey.cred_id());
    let id = challenge_id();
    let name = if req.name.trim().is_empty() {
        "Passkey"
    } else {
        req.name.trim()
    };
    db::insert_passkey(
        &conn,
        &id,
        &claims.user_id,
        name,
        &credential_id,
        &credential_json,
    )?;
    let record = db::list_passkeys(&conn, &claims.user_id)?
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(|| AppError::Internal("passkey missing after insert".into()))?;
    Ok((StatusCode::CREATED, Json(record)))
}

/// GET /api/auth/passkeys — list the caller's passkeys (credential JSON hidden).
pub async fn list_user_passkeys(
    headers: HeaderMap,
    State(state): State<std::sync::Arc<AppState>>,
) -> std::result::Result<Json<Vec<PasskeyRecord>>, AppError> {
    let claims = extract_claims(&headers)?;
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(Json(db::list_passkeys(&conn, &claims.user_id)?))
}

pub async fn delete_user_passkey(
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
    if !db::delete_passkey(&conn, &id, &claims.user_id)? {
        return Err(AppError::NotFound("passkey not found".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// POST /api/auth/passkeys/login/start — passwordless authentication challenge.
/// Email is optional; without it all discoverable credentials are allowed.
pub async fn passkey_login_start(
    State(state): State<std::sync::Arc<AppState>>,
    Json(req): Json<PasskeyLoginStartRequest>,
) -> std::result::Result<Json<Value>, AppError> {
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let (user_id, records) = if req.email.trim().is_empty() {
        (String::new(), db::list_all_passkeys(&conn)?)
    } else {
        let (user_id, _, _, _, _) =
            db::find_user_by_email(&conn, req.email.trim())?.ok_or_else(|| {
                AppError::BadRequest("no passkeys are available for that user".into())
            })?;
        let records = db::list_passkeys(&conn, &user_id)?;
        (user_id, records)
    };
    let passkeys = decode_passkeys(&records);
    if passkeys.is_empty() {
        return Err(AppError::BadRequest("no passkeys are available".into()));
    }
    let (challenge, auth_state) = webauthn(&conn)?
        .start_passkey_authentication(&passkeys)
        .map_err(|e| AppError::BadRequest(format!("passkey login start: {e}")))?;
    let id = challenge_id();
    let state_json = serde_json::to_string(&auth_state)
        .map_err(|e| AppError::Internal(format!("serialize passkey challenge: {e}")))?;
    db::store_passkey_challenge(&conn, &id, &user_id, "login", &state_json)?;
    Ok(Json(serde_json::json!({
        "challenge_id": id,
        "public_key": challenge.public_key,
    })))
}

/// POST /api/auth/passkeys/login/finish — verify assertion and create a session.
pub async fn passkey_login_finish(
    State(state): State<std::sync::Arc<AppState>>,
    Json(req): Json<PasskeyLoginFinishRequest>,
) -> std::result::Result<Json<LoginResponse>, AppError> {
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let (_, challenge_state) = db::take_passkey_challenge(&conn, &req.challenge_id, "login")?
        .ok_or_else(|| AppError::BadRequest("invalid or expired passkey challenge".into()))?;
    let auth_state: PasskeyAuthentication = serde_json::from_str(&challenge_state)
        .map_err(|e| AppError::Internal(format!("decode passkey challenge: {e}")))?;
    let result = webauthn(&conn)?
        .finish_passkey_authentication(&req.credential, &auth_state)
        .map_err(|e| AppError::Unauthorized(format!("passkey authentication failed: {e}")))?;
    let credential_id = credential_key(result.cred_id());
    let record = db::get_passkey_by_credential_id(&conn, &credential_id)?
        .ok_or_else(|| AppError::Unauthorized("passkey credential is not registered".into()))?;
    let mut passkey: Passkey = serde_json::from_str(&record.credential)
        .map_err(|e| AppError::Internal(format!("decode passkey: {e}")))?;
    if passkey.update_credential(&result).unwrap_or(false) {
        let credential_json = serde_json::to_string(&passkey)
            .map_err(|e| AppError::Internal(format!("serialize passkey: {e}")))?;
        db::update_passkey_credential(&conn, &record.id, &credential_json)?;
    }
    let user = db::get_user(&conn, &record.user_id)?
        .ok_or_else(|| AppError::Unauthorized("passkey user not found".into()))?;
    Ok(Json(auth::session_login_response(&conn, &user)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_state_survives_json_roundtrip() {
        let origin = url::Url::parse("http://localhost:8080").unwrap();
        let webauthn = WebauthnBuilder::new("localhost", &origin)
            .unwrap()
            .build()
            .unwrap();
        let user = uuid::Uuid::new_v4();
        let (_challenge, state) = webauthn
            .start_passkey_registration(user, "u@example.com", "u@example.com", None)
            .unwrap();
        let json = serde_json::to_string(&state).unwrap();
        let restored: PasskeyRegistration = serde_json::from_str(&json).unwrap();
        drop(restored);
    }
}
