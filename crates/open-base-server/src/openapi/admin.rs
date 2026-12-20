pub fn paths() -> serde_json::Map<String, serde_json::Value> {
    serde_json::json!({
        "/api/migrations": {"get": {"summary": "List applied schema migrations", "tags": ["Migrations"], "responses": {"200": {"description": "Applied migration metadata"}}}},
        "/api/migrations/export": {"get": {"summary": "Export versioned collection schema and seed data", "description": "Produces a versioned JSON migration containing collection definitions, rules/field ACL metadata and optionally seed records.", "tags": ["Migrations"], "responses": {"200": {"description": "Migration document"}}}},
        "/api/migrations/apply": {"post": {"summary": "Apply or diff a schema migration", "description": "Applying validates and replays the versioned schema plus seed records idempotently; existing seed IDs are skipped.", "tags": ["Migrations"], "requestBody": {"content": {"application/json": {"schema": {"type": "object", "properties": {"migration": {"type": "object"}}}}}}, "responses": {"200": {"description": "Apply result or diff"}}}},
        "/api/types/typescript": {"get": {"summary": "Generate TypeScript types from collection schemas", "tags": ["Developer tools"], "responses": {"200": {"description": "TypeScript source", "content": {"text/plain": {}}}}}}
    }).as_object().unwrap().clone()
}
