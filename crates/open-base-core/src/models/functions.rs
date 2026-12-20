use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A stored edge function: JS source executed by the embedded QuickJS runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Function {
    pub name: String,
    pub code: String,
    /// `public`, `authenticated` or `admin`.
    #[serde(default = "default_invocation_policy")]
    pub invocation_policy: String,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: i64,
    #[serde(default)]
    pub allow_fetch: bool,
    #[serde(default)]
    pub allow_write: bool,
    #[serde(default)]
    pub allow_secrets: bool,
    /// Comma-separated host allowlist for controlled fetch; `*` permits all.
    #[serde(default)]
    pub fetch_hosts: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct UpsertFunctionRequest {
    pub name: String,
    pub code: String,
    #[serde(default = "default_invocation_policy")]
    pub invocation_policy: String,
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: i64,
    #[serde(default)]
    pub allow_fetch: bool,
    #[serde(default)]
    pub allow_write: bool,
    #[serde(default)]
    pub allow_secrets: bool,
    #[serde(default)]
    pub fetch_hosts: String,
}

#[derive(Debug, Deserialize)]
pub struct InvokeFunctionRequest {
    #[serde(default)]
    pub input: Value,
}

fn default_invocation_policy() -> String {
    "authenticated".into()
}

fn default_timeout_ms() -> i64 {
    5_000
}

#[derive(Debug, Serialize)]
pub struct FunctionLog {
    pub id: String,
    pub function_name: String,
    pub status: String,
    pub input: String,
    pub result: String,
    pub error: String,
    pub duration_ms: i64,
    pub user_id: String,
    pub created_at: String,
}
