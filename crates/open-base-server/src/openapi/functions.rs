//! OpenAPI paths for edge functions (`/api/functions`).

pub fn paths() -> serde_json::Map<String, serde_json::Value> {
    serde_json::json!({
        "/api/functions": {
            "get": {"summary": "List edge functions (admin)", "tags": ["Functions"], "responses": {"200": {"description": "Stored functions"}}},
            "post": {"summary": "Create or replace an edge function (admin)", "description": "Supports invocation_policy, timeout_ms, controlled fetch/write/secrets capabilities and fetch_hosts.", "tags": ["Functions"], "responses": {"200": {"description": "Stored function"}}}
        },
        "/api/functions/{name}": {
            "post": {"summary": "Invoke synchronously", "description": "Access depends on the function invocation_policy. Returns `{result}` and records an execution log.", "tags": ["Functions"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Result"}, "401": {"description": "Authentication required"}, "403": {"description": "Policy denied"}}},
            "delete": {"summary": "Delete function (admin)", "tags": ["Functions"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"204": {"description": "Deleted"}}}
        },
        "/api/functions/{name}/async": {"post": {"summary": "Invoke asynchronously", "tags": ["Functions"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"202": {"description": "Invocation accepted"}}}},
        "/api/functions/{name}/logs": {"get": {"summary": "List execution logs (admin)", "tags": ["Functions"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Execution logs"}}}},
        "/api/function-invocations/{id}": {"get": {"summary": "Poll an invocation", "tags": ["Functions"], "parameters": [{"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Invocation log"}}}}
    }).as_object().unwrap().clone()
}
