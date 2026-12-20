//! Embedded JavaScript runtime for edge functions, backed by QuickJS
//! (via `rquickjs`). Each invocation runs in a fresh runtime + context.
//! Host bindings are capability-controlled per function.

use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rquickjs::{Context, Runtime, prelude::Func};
use serde_json::{Value, json};

use open_base_core::db;
use open_base_core::models::AppError;
use open_base_kv::cache::CacheStore;

/// 64 MiB heap cap per invocation.
const MAX_MEMORY: usize = 64 * 1024 * 1024;
/// 8 MiB native stack cap per invocation.
const MAX_STACK: usize = 8 * 1024 * 1024;
const MAX_FETCH_BODY: usize = 1024 * 1024;

/// Host capabilities and resources available to one invocation.
#[derive(Clone)]
pub struct FunctionHost {
    pub db_path: PathBuf,
    pub storage_dir: PathBuf,
    pub cache: Arc<CacheStore>,
    pub secrets_key: Vec<u8>,
    pub timeout: Duration,
    pub allow_fetch: bool,
    pub allow_write: bool,
    pub allow_secrets: bool,
    pub fetch_hosts: String,
}

fn js_err(e: rquickjs::Error) -> AppError {
    AppError::BadRequest(format!("function error: {e}"))
}

fn conn(host: &FunctionHost) -> Result<rusqlite::Connection, String> {
    rusqlite::Connection::open(&host.db_path).map_err(|e| format!("open db: {e}"))
}

fn require_write(host: &FunctionHost) -> Result<(), String> {
    if host.allow_write {
        Ok(())
    } else {
        Err("write host binding is disabled for this function".into())
    }
}

fn str_arg<'a>(req: &'a Value, key: &str) -> Result<&'a str, String> {
    req.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string argument '{key}'"))
}

fn host_allowed(hosts: &str, url: &reqwest::Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    hosts.split(',').map(str::trim).any(|pattern| {
        pattern == "*"
            || pattern.eq_ignore_ascii_case(host)
            || pattern
                .strip_prefix("*.")
                .is_some_and(|suffix| host.ends_with(&format!(".{suffix}")))
    })
}

fn execute_fetch(host: &FunctionHost, req: &Value) -> Result<Value, String> {
    if !host.allow_fetch {
        return Err("fetch host binding is disabled for this function".into());
    }
    let raw_url = str_arg(req, "url")?;
    let url = reqwest::Url::parse(raw_url).map_err(|e| format!("invalid url: {e}"))?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("only credential-free http(s) URLs are allowed".into());
    }
    if !host_allowed(&host.fetch_hosts, &url) {
        return Err(format!(
            "host '{}' is not in this function's allowlist",
            url.host_str().unwrap_or("")
        ));
    }
    let method = str_arg(req, "method").unwrap_or("GET").to_uppercase();
    if !matches!(
        method.as_str(),
        "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD"
    ) {
        return Err("unsupported fetch method".into());
    }
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        // Redirects are not followed automatically: a redirect target would
        // otherwise bypass the per-function host allowlist.
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| format!("fetch client: {e}"))?;
    let mut request = client.request(
        method.parse().map_err(|_| "invalid method".to_string())?,
        url,
    );
    if let Some(headers) = req.get("headers").and_then(Value::as_object) {
        for (name, value) in headers {
            if let Some(value) = value.as_str() {
                request = request.header(name, value);
            }
        }
    }
    if let Some(body) = req.get("body").and_then(Value::as_str) {
        request = request.body(body.to_string());
    }
    let response = request.send().map_err(|e| format!("fetch failed: {e}"))?;
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .filter_map(|(k, v)| {
            v.to_str()
                .ok()
                .map(|v| (k.to_string(), Value::String(v.to_string())))
        })
        .collect::<serde_json::Map<_, _>>();
    let mut limited = response.take((MAX_FETCH_BODY + 1) as u64);
    let mut bytes = Vec::new();
    limited
        .read_to_end(&mut bytes)
        .map_err(|e| format!("read fetch body: {e}"))?;
    if bytes.len() > MAX_FETCH_BODY {
        return Err("fetch response exceeded 1 MiB limit".into());
    }
    Ok(json!({
        "status": status,
        "headers": headers,
        "body": String::from_utf8_lossy(&bytes),
    }))
}

fn execute_host(host: &FunctionHost, payload: &str) -> String {
    let result = (|| -> Result<Value, String> {
        let req: Value =
            serde_json::from_str(payload).map_err(|e| format!("invalid host request: {e}"))?;
        let op = str_arg(&req, "op")?;
        if op == "fetch" {
            return execute_fetch(host, &req);
        }
        let conn = conn(host)?;
        match op {
            "collections.list" => {
                serde_json::to_value(db::list_collections(&conn).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())
            }
            "collections.get" => serde_json::to_value(
                db::get_collection(&conn, str_arg(&req, "collection")?)
                    .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string()),
            "records.list" => serde_json::to_value(
                db::list_records(&conn, str_arg(&req, "collection")?, 1, 1000, "")
                    .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string()),
            "records.get" => serde_json::to_value(
                db::get_record(&conn, str_arg(&req, "collection")?, str_arg(&req, "id")?)
                    .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string()),
            "records.create" => {
                require_write(host)?;
                let id = req
                    .get("id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| uuid::Uuid::new_v4().to_string().replace('-', ""));
                let data = req.get("data").cloned().unwrap_or_else(|| json!({}));
                serde_json::to_value(
                    db::insert_record(&conn, str_arg(&req, "collection")?, &id, &data)
                        .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())
            }
            "records.update" => {
                require_write(host)?;
                let data = req.get("data").cloned().unwrap_or_else(|| json!({}));
                serde_json::to_value(
                    db::update_record(
                        &conn,
                        str_arg(&req, "collection")?,
                        str_arg(&req, "id")?,
                        &data,
                    )
                    .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())
            }
            "records.delete" => {
                require_write(host)?;
                db::delete_record(&conn, str_arg(&req, "collection")?, str_arg(&req, "id")?)
                    .map_err(|e| e.to_string())?;
                Ok(Value::Null)
            }
            "cache.get" => serde_json::to_value(
                host.cache
                    .get(&conn, str_arg(&req, "key")?)
                    .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string()),
            "cache.set" => {
                require_write(host)?;
                serde_json::to_value(
                    host.cache
                        .set(
                            &conn,
                            str_arg(&req, "key")?,
                            str_arg(&req, "value")?,
                            req.get("ttl").and_then(Value::as_i64).unwrap_or(0),
                        )
                        .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())
            }
            "cache.delete" => {
                require_write(host)?;
                serde_json::to_value(
                    host.cache
                        .delete(&conn, str_arg(&req, "key")?)
                        .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())
            }
            "secrets.get" => {
                if !host.allow_secrets {
                    return Err("secrets host binding is disabled for this function".into());
                }
                let wanted = str_arg(&req, "name")?;
                let secret = db::list_secrets(&conn)
                    .map_err(|e| e.to_string())?
                    .into_iter()
                    .find(|s| s.name == wanted || s.id == wanted);
                match secret {
                    Some(s) => Ok(Value::String(
                        crate::secrets::decrypt_secret(&host.secrets_key, &s.value)
                            .map_err(|e| e.to_string())?,
                    )),
                    None => Ok(Value::Null),
                }
            }
            "storage.list" => serde_json::to_value(
                db::list_files(&conn, str_arg(&req, "bucket")?, 1, 1000)
                    .map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string()),
            "storage.read" => {
                let file = db::get_file(&conn, str_arg(&req, "id")?)
                    .map_err(|e| e.to_string())?
                    .ok_or("file not found")?;
                let path = host
                    .storage_dir
                    .join("storage")
                    .join(&file.bucket)
                    .join(&file.id);
                let bytes = std::fs::read(path).map_err(|e| format!("read file: {e}"))?;
                Ok(Value::String(String::from_utf8_lossy(&bytes).to_string()))
            }
            "storage.write" => {
                require_write(host)?;
                let bucket = str_arg(&req, "bucket")?;
                if db::get_bucket(&conn, bucket)
                    .map_err(|e| e.to_string())?
                    .is_none()
                {
                    return Err("bucket not found".into());
                }
                let filename = str_arg(&req, "filename")?;
                if filename.contains('/') || filename.contains('\\') || filename.contains("..") {
                    return Err("invalid filename".into());
                }
                let content = str_arg(&req, "content")?;
                let mime = str_arg(&req, "mime_type").unwrap_or("text/plain");
                let id = uuid::Uuid::new_v4().to_string().replace('-', "");
                let dir = host.storage_dir.join("storage").join(bucket);
                std::fs::create_dir_all(&dir).map_err(|e| format!("create storage dir: {e}"))?;
                std::fs::write(dir.join(&id), content).map_err(|e| format!("write file: {e}"))?;
                serde_json::to_value(
                    db::insert_file(&conn, bucket, &id, filename, mime, content.len() as i64)
                        .map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())
            }
            "storage.delete" => {
                require_write(host)?;
                let file = db::get_file(&conn, str_arg(&req, "id")?)
                    .map_err(|e| e.to_string())?
                    .ok_or("file not found")?;
                let _ = db::delete_file(&conn, &file.id);
                let _ = std::fs::remove_file(
                    host.storage_dir
                        .join("storage")
                        .join(&file.bucket)
                        .join(&file.id),
                );
                Ok(Value::Null)
            }
            _ => Err(format!("unknown host operation '{op}'")),
        }
    })();
    match result {
        Ok(value) => json!({"ok": true, "result": value}).to_string(),
        Err(error) => json!({"ok": false, "error": error}).to_string(),
    }
}

fn host_api_source() -> &'static str {
    r#"
function __openBaseCall(op, args) {
  const raw = __open_base_host(JSON.stringify(Object.assign({ op }, args || {})));
  const res = JSON.parse(raw);
  if (!res.ok) throw new Error(res.error || 'host operation failed');
  return res.result;
}
const openbase = {
  collections: {
    list: () => __openBaseCall('collections.list'),
    get: (collection) => __openBaseCall('collections.get', { collection }),
  },
  records: {
    list: (collection) => __openBaseCall('records.list', { collection }),
    get: (collection, id) => __openBaseCall('records.get', { collection, id }),
    create: (collection, data, id) => __openBaseCall('records.create', { collection, data, id }),
    update: (collection, id, data) => __openBaseCall('records.update', { collection, id, data }),
    delete: (collection, id) => __openBaseCall('records.delete', { collection, id }),
  },
  cache: {
    get: (key) => __openBaseCall('cache.get', { key }),
    set: (key, value, ttl) => __openBaseCall('cache.set', { key, value: String(value), ttl }),
    delete: (key) => __openBaseCall('cache.delete', { key }),
  },
  secrets: { get: (name) => __openBaseCall('secrets.get', { name }) },
  storage: {
    list: (bucket) => __openBaseCall('storage.list', { bucket }),
    read: (bucket, id) => __openBaseCall('storage.read', { bucket, id }),
    write: (bucket, filename, content, mime_type) => __openBaseCall('storage.write', { bucket, filename, content: String(content), mime_type }),
    delete: (bucket, id) => __openBaseCall('storage.delete', { bucket, id }),
  },
};
function fetch(url, options) {
  options = options || {};
  return __openBaseCall('fetch', { url, method: options.method || 'GET', headers: options.headers || {}, body: options.body });
}
"#
}

/// Runs `code` without any host bindings. Kept for pure computation tests and
/// as the safe default runtime.
pub fn run(code: &str, input: &Value) -> Result<Value, AppError> {
    run_with_host(code, input, None)
}

/// Runs `code` with optional controlled host bindings and a wall-clock
/// interrupt timeout. The JavaScript `handler(input)` result must be JSON
/// serializable. Host operations themselves are synchronous and capability
/// checked inside the sandbox boundary.
pub fn run_with_host(
    code: &str,
    input: &Value,
    host: Option<FunctionHost>,
) -> Result<Value, AppError> {
    let rt = Runtime::new().map_err(|e| AppError::Internal(format!("js runtime: {e}")))?;
    rt.set_memory_limit(MAX_MEMORY);
    rt.set_max_stack_size(MAX_STACK);
    let timeout = host
        .as_ref()
        .map(|h| h.timeout)
        .unwrap_or_else(|| Duration::from_millis(5_000));
    let start = Instant::now();
    rt.set_interrupt_handler(Some(Box::new(move || start.elapsed() >= timeout)));
    let ctx = Context::full(&rt).map_err(|e| AppError::Internal(format!("js context: {e}")))?;

    let source = format!(
        "{host_api}\n{code}\n;(() => {{\n\
         \x20 const f = typeof handler === 'function' ? handler\n\
         \x20   : (typeof main === 'function' ? main : null);\n\
         \x20 if (!f) return JSON.stringify({{ __error: 'no handler or main function defined' }});\n\
         \x20 try {{\n\
         \x20   return JSON.stringify(f(JSON.parse(__open_base_input)) ?? null);\n\
         \x20 }} catch (e) {{\n\
         \x20   return JSON.stringify({{ __error: String(e && e.message ? e.message : e) }});\n\
         \x20 }}\n\
         }})()",
        host_api = host_api_source(),
    );

    let out: String = ctx
        .with(|ctx| -> rquickjs::Result<String> {
            ctx.globals().set("__open_base_input", input.to_string())?;
            if let Some(host) = host {
                ctx.globals().set(
                    "__open_base_host",
                    Func::from(move |payload: String| -> String { execute_host(&host, &payload) }),
                )?;
            } else {
                ctx.globals().set(
                    "__open_base_host",
                    Func::from(|_: String| -> String {
                        json!({"ok": false, "error": "host bindings unavailable"}).to_string()
                    }),
                )?;
            }
            ctx.eval(source.as_bytes())
        })
        .map_err(js_err)?;

    let value: Value =
        serde_json::from_str(&out).map_err(|e| AppError::Internal(format!("js result: {e}")))?;
    if let Some(err) = value.get("__error").and_then(|v| v.as_str()) {
        return Err(AppError::BadRequest(format!("function error: {err}")));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn handler_receives_input() {
        let out = run(
            "function handler(input) { return { doubled: input.n * 2 }; }",
            &json!({"n": 21}),
        )
        .unwrap();
        assert_eq!(out, json!({"doubled": 42}));
    }

    #[test]
    fn main_fallback() {
        let out = run("function main() { return 'ok'; }", &json!(null)).unwrap();
        assert_eq!(out, json!("ok"));
    }

    #[test]
    fn js_exception_is_bad_request() {
        let err = run(
            "function handler() { throw new Error('boom'); }",
            &json!(null),
        )
        .unwrap_err();
        assert!(matches!(err, AppError::BadRequest(_)));
    }

    #[test]
    fn missing_handler_is_error() {
        let err = run("const x = 1;", &json!(null)).unwrap_err();
        assert!(matches!(err, AppError::BadRequest(_)));
    }

    #[test]
    fn timeout_interrupts_infinite_loop() {
        let err = run("function handler() { while (true) {} }", &json!(null)).unwrap_err();
        assert!(matches!(err, AppError::BadRequest(_)));
    }
}
