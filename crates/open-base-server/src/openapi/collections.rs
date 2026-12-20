pub fn paths() -> serde_json::Map<String, serde_json::Value> {
    serde_json::json!({
        "/api/collections": {
            "get": {"summary": "List collections", "tags": ["Collections"], "responses": {"200": {"description": "Collections"}}},
            "post": {"summary": "Create collection", "description": "The schema supports typed fields plus `required`, `optional`, `unique`, `default`, `indexed`, relation metadata and field-level access controls.", "tags": ["Collections"], "responses": {"201": {"description": "Created collection"}, "409": {"description": "Already exists"}}}
        },
        "/api/collections/{name}": {
            "get": {"summary": "Get collection", "tags": ["Collections"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Collection including schema, indexes, rules and field ACLs"}}},
            "patch": {"summary": "Update collection schema/rules", "description": "Newly declared unique/indexed fields create SQLite indexes and relation fields are validated against target collections.", "tags": ["Collections"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Updated collection"}}},
            "delete": {"summary": "Delete collection", "tags": ["Collections"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"204": {"description": "Deleted"}}}
        },
        "/api/collections/{name}/records": {
            "get": {"summary": "List records", "description": "Supports pagination, PocketBase-style filters, sorting, relation expansion and `search`. Search uses SQLite FTS5 when a full-text index exists and otherwise falls back to a safe LIKE scan.", "tags": ["Records"], "parameters": [
                {"name": "name", "in": "path", "required": true, "schema": {"type": "string"}},
                {"name": "page", "in": "query", "schema": {"type": "integer", "default": 1}},
                {"name": "per_page", "in": "query", "schema": {"type": "integer", "default": 20}},
                {"name": "search", "in": "query", "schema": {"type": "string"}},
                {"name": "filter", "in": "query", "schema": {"type": "string"}},
                {"name": "sort", "in": "query", "schema": {"type": "string"}},
                {"name": "expand", "in": "query", "schema": {"type": "string"}, "description": "Comma-separated relation fields declared in the schema. Expanded records are authorized against target-collection view rules and field ACLs."}
            ], "responses": {"200": {"description": "Paginated records"}}},
            "post": {"summary": "Create record", "description": "Schema validation enforces required/optional fields, types, unique constraints and declared relation targets.", "tags": ["Records"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"201": {"description": "Created record"}, "400": {"description": "Schema/constraint violation"}}}
        },
        "/api/collections/{name}/records/{id}": {
            "get": {"summary": "Get record", "description": "Field-level access controls remove protected fields the caller cannot view. `expand` follows only schema-declared relations and applies target authorization.", "tags": ["Records"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Record"}}},
            "patch": {"summary": "Partially update record", "description": "Merges only supplied fields into the existing JSON document. Use PUT for full-document replacement.", "tags": ["Records"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Updated record"}}},
            "put": {"summary": "Replace record data", "description": "Replaces the complete JSON document after schema validation.", "tags": ["Records"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Replaced record"}}},
            "delete": {"summary": "Delete record", "tags": ["Records"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"204": {"description": "Deleted"}}}
        }
    }).as_object().unwrap().clone()
}
