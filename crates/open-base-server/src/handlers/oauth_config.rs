//! OAuth2 provider table, client config resolution and the signed `state`
//! token used to protect the authorize→callback round-trip.

use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::*;

#[derive(Clone)]
pub(crate) struct Provider {
    pub authorize: String,
    pub token: String,
    pub userinfo: String,
    pub scope: String,
}

fn builtin_provider(name: &str) -> Option<Provider> {
    let (authorize, token, userinfo, scope) = match name {
        "google" => (
            "https://accounts.google.com/o/oauth2/v2/auth",
            "https://oauth2.googleapis.com/token",
            "https://openidconnect.googleapis.com/v1/userinfo",
            "openid email profile",
        ),
        "github" => (
            "https://github.com/login/oauth/authorize",
            "https://github.com/login/oauth/access_token",
            "https://api.github.com/user",
            "read:user user:email",
        ),
        "gitlab" => (
            "https://gitlab.com/oauth/authorize",
            "https://gitlab.com/oauth/token",
            "https://gitlab.com/api/v4/user",
            "read_user",
        ),
        "discord" => (
            "https://discord.com/oauth2/authorize",
            "https://discord.com/api/oauth2/token",
            "https://discord.com/api/users/@me",
            "identify email",
        ),
        _ => return None,
    };
    Some(Provider {
        authorize: authorize.into(),
        token: token.into(),
        userinfo: userinfo.into(),
        scope: scope.into(),
    })
}

fn valid_provider_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn setting_conn(conn: &rusqlite::Connection, key: &str) -> Option<String> {
    db::get_setting(conn, key)
        .ok()
        .flatten()
        .filter(|s| !s.is_empty())
}

fn env_oidc(provider: &str, suffix: &str) -> Option<String> {
    std::env::var(format!(
        "OIDC_{}_{}",
        provider.to_uppercase().replace('-', "_"),
        suffix
    ))
    .ok()
}

fn setting_or_env(
    conn: &rusqlite::Connection,
    provider: &str,
    key: &str,
    env_suffix: &str,
) -> Option<String> {
    setting_conn(conn, &format!("oidc_{provider}_{key}"))
        .or_else(|| setting_conn(conn, &format!("oauth_{provider}_{key}")))
        .or_else(|| env_oidc(provider, env_suffix))
}

/// Resolves either a built-in provider or a generic OIDC provider. Generic
/// providers are configured with `oidc_{name}_issuer` (discovery document)
/// or explicit `oidc_{name}_authorize_url`, `_token_url` and `_userinfo_url`.
pub(crate) async fn resolve_provider(
    state: &AppState,
    name: &str,
) -> std::result::Result<Provider, AppError> {
    if let Some(p) = builtin_provider(name) {
        return Ok(p);
    }
    if !valid_provider_name(name) {
        return Err(AppError::NotFound(format!(
            "unknown oauth provider '{name}'"
        )));
    }
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let mut authorize = setting_or_env(&conn, name, "authorize_url", "AUTHORIZE_URL");
    let mut token = setting_or_env(&conn, name, "token_url", "TOKEN_URL");
    let mut userinfo = setting_or_env(&conn, name, "userinfo_url", "USERINFO_URL");
    let scope = setting_or_env(&conn, name, "scope", "SCOPE")
        .unwrap_or_else(|| "openid email profile".into());

    if (authorize.is_none() || token.is_none() || userinfo.is_none())
        && let Some(issuer) = setting_or_env(&conn, name, "issuer", "ISSUER")
    {
        let discovery_url = format!(
            "{}/.well-known/openid-configuration",
            issuer.trim_end_matches('/')
        );
        let doc: serde_json::Value = state
            .http_client
            .get(&discovery_url)
            .send()
            .await
            .map_err(|e| AppError::Internal(format!("oidc discovery: {e}")))?
            .json()
            .await
            .map_err(|e| AppError::Internal(format!("oidc discovery parse: {e}")))?;
        authorize = authorize.or_else(|| {
            doc.get("authorization_endpoint")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
        token = token.or_else(|| {
            doc.get("token_endpoint")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
        userinfo = userinfo.or_else(|| {
            doc.get("userinfo_endpoint")
                .and_then(Value::as_str)
                .map(str::to_string)
        });
    }

    match (authorize, token, userinfo) {
        (Some(authorize), Some(token), Some(userinfo))
            if authorize.starts_with("https://")
                && token.starts_with("https://")
                && userinfo.starts_with("https://") =>
        {
            Ok(Provider {
                authorize,
                token,
                userinfo,
                scope,
            })
        }
        _ => Err(AppError::BadRequest(format!(
            "oidc provider '{name}' is not configured"
        ))),
    }
}

fn env_key(provider: &str, suffix: &str) -> String {
    format!("OAUTH_{}_{}", provider.to_uppercase(), suffix)
}

/// Client id/secret: `_settings` first, env vars as fallback.
pub(crate) async fn client_config(
    state: &AppState,
    provider: &str,
) -> std::result::Result<(String, String), AppError> {
    let conn = state
        .db
        .get()
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
    let get = |key: &str| {
        db::get_setting(&conn, key)
            .ok()
            .flatten()
            .filter(|s| !s.is_empty())
    };
    let missing = || AppError::BadRequest(format!("oauth provider '{provider}' is not configured"));
    let id = get(&format!("oauth_{provider}_client_id"))
        .or_else(|| get(&format!("oidc_{provider}_client_id")))
        .or_else(|| std::env::var(env_key(provider, "CLIENT_ID")).ok())
        .or_else(|| {
            std::env::var(format!(
                "OIDC_{}_CLIENT_ID",
                provider.to_uppercase().replace('-', "_")
            ))
            .ok()
        })
        .ok_or_else(missing)?;
    let secret = get(&format!("oauth_{provider}_client_secret"))
        .or_else(|| get(&format!("oidc_{provider}_client_secret")))
        .or_else(|| std::env::var(env_key(provider, "CLIENT_SECRET")).ok())
        .or_else(|| {
            std::env::var(format!(
                "OIDC_{}_CLIENT_SECRET",
                provider.to_uppercase().replace('-', "_")
            ))
            .ok()
        })
        .ok_or_else(missing)?;
    Ok((id, secret))
}

pub(crate) fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct OAuthState {
    purpose: String,
    provider: String,
    nonce: String,
    exp: usize,
    iat: usize,
}

fn state_secret() -> String {
    std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret-change-in-production".into())
}

pub(crate) fn make_state(provider: &str) -> Result<String> {
    let now = chrono::Utc::now().timestamp() as usize;
    let claims = OAuthState {
        purpose: "oauth".into(),
        provider: provider.into(),
        nonce: Uuid::new_v4().to_string(),
        exp: now + 600,
        iat: now,
    };
    let key = EncodingKey::from_secret(state_secret().as_bytes())
        .map_err(|e| AppError::Internal(format!("state key: {e}")))?;
    encode(&Header::default(), &claims, &key).map_err(|e| AppError::Internal(format!("state: {e}")))
}

pub(crate) fn check_state(token: &str, provider: &str) -> Result<()> {
    let key = DecodingKey::from_secret(state_secret().as_bytes())
        .map_err(|e| AppError::Internal(format!("state key: {e}")))?;
    let claims = decode::<OAuthState>(token, &key, &Validation::default())
        .map_err(|_| AppError::BadRequest("invalid oauth state".into()))?
        .claims;
    if claims.purpose != "oauth" || claims.provider != provider {
        return Err(AppError::BadRequest("invalid oauth state".into()));
    }
    Ok(())
}
