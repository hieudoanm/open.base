//! Edge-functions client — `/api/functions`.
//!
//! Management (list/upsert/remove) requires an admin token; [`invoke`]
//! is open and uses the client's current Bearer token, if any, as the
//! function's `auth` context.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::Result;
use crate::http::{HttpClient, json_body};
use crate::records::url_encode;
use crate::types::{EdgeFunction, FunctionLog};

/// Function deployment options. Host capabilities are deny-by-default.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FunctionOptions {
    /// `public`, `authenticated` or `admin`.
    pub invocation_policy: Option<String>,
    pub timeout_ms: Option<i64>,
    pub allow_fetch: Option<bool>,
    pub allow_write: Option<bool>,
    pub allow_secrets: Option<bool>,
    /// Comma-separated host allowlist, or `*`.
    pub fetch_hosts: Option<String>,
}

/// Edge functions client.
#[derive(Debug, Clone)]
pub struct FunctionsClient {
    http: HttpClient,
}

impl FunctionsClient {
    pub(crate) fn new(http: HttpClient) -> Self {
        FunctionsClient { http }
    }

    /// Lists every stored function.
    pub async fn list(&self) -> Result<Vec<EdgeFunction>> {
        self.http.get("/api/functions").await
    }

    /// Creates or replaces a function by name using server-default policies.
    pub async fn upsert(&self, name: &str, code: &str) -> Result<EdgeFunction> {
        self.upsert_with_options(name, code, &FunctionOptions::default())
            .await
    }

    /// Creates or replaces a function with invocation policy, timeout and
    /// controlled host-capability settings.
    pub async fn upsert_with_options(
        &self,
        name: &str,
        code: &str,
        opts: &FunctionOptions,
    ) -> Result<EdgeFunction> {
        self.http
            .post(
                "/api/functions",
                json_body(json!({
                    "name": name,
                    "code": code,
                    "invocation_policy": opts.invocation_policy.clone().unwrap_or_else(|| "authenticated".into()),
                    "timeout_ms": opts.timeout_ms.unwrap_or(5_000),
                    "allow_fetch": opts.allow_fetch.unwrap_or(false),
                    "allow_write": opts.allow_write.unwrap_or(false),
                    "allow_secrets": opts.allow_secrets.unwrap_or(false),
                    "fetch_hosts": opts.fetch_hosts.clone().unwrap_or_default(),
                })),
            )
            .await
    }

    /// Invokes asynchronously and returns the invocation/log id.
    pub async fn invoke_async(&self, name: &str, input: Option<Value>) -> Result<String> {
        let res: Value = self
            .http
            .post(
                &format!("/api/functions/{}/async", url_encode(name)),
                json_body(json!({ "input": input })),
            )
            .await?;
        res.get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| crate::error::OpenBaseError::Codec("missing invocation id".into()))
    }

    /// Polls one synchronous/asynchronous invocation log by id.
    pub async fn invocation(&self, id: &str) -> Result<FunctionLog> {
        self.http
            .get(&format!("/api/function-invocations/{}", url_encode(id)))
            .await
    }

    /// Recent execution logs for a function (admin).
    pub async fn logs(&self, name: &str) -> Result<Vec<FunctionLog>> {
        self.http
            .get(&format!("/api/functions/{}/logs", url_encode(name)))
            .await
    }

    /// Deletes a function by name.
    pub async fn remove(&self, name: &str) -> Result<()> {
        self.http
            .delete(&format!("/api/functions/{}", url_encode(name)))
            .await
    }

    /// Invokes `name` with `input`; resolves to the handler's return value.
    /// The handler receives `{ input, auth }` — `auth` is populated when the
    /// client holds a session token.
    pub async fn invoke<T: serde::de::DeserializeOwned>(
        &self,
        name: &str,
        input: Option<Value>,
    ) -> Result<T> {
        let res: Value = self
            .http
            .post(
                &format!("/api/functions/{}", url_encode(name)),
                json_body(json!({ "input": input })),
            )
            .await?;
        serde_json::from_value(res.get("result").cloned().unwrap_or(Value::Null))
            .map_err(|e| crate::error::OpenBaseError::Codec(format!("decode result: {e}")))
    }
}
