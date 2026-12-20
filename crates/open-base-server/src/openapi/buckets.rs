pub fn paths() -> serde_json::Map<String, serde_json::Value> {
    serde_json::json!({
        "/api/buckets": {
            "get": {"summary": "List buckets", "tags": ["Buckets"], "responses": {"200": {"description": "Bucket list"}}},
            "post": {"summary": "Create bucket", "tags": ["Buckets"], "responses": {"201": {"description": "Created bucket"}, "409": {"description": "Already exists"}}}
        },
        "/api/buckets/{name}": {
            "get": {"summary": "Get bucket", "tags": ["Buckets"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Bucket"}}},
            "delete": {"summary": "Delete bucket", "tags": ["Buckets"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"204": {"description": "Deleted"}}}
        },
        "/api/buckets/{name}/files": {
            "get": {"summary": "List files", "tags": ["Files"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "path", "in": "query", "schema": {"type": "string"}}], "responses": {"200": {"description": "Paginated files"}}},
            "post": {"summary": "Direct multipart upload", "description": "Optional multipart `path` and JSON `metadata` fields are stored with the file.", "tags": ["Files"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"201": {"description": "File record"}}}
        },
        "/api/buckets/{name}/uploads": {"post": {"summary": "Create resumable upload session", "tags": ["Files", "Uploads"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"201": {"description": "Upload session"}}}},
        "/api/buckets/{name}/uploads/{id}": {
            "get": {"summary": "Get resumable upload session", "tags": ["Files", "Uploads"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Upload session"}}},
            "head": {"summary": "Get upload offset/length headers", "tags": ["Files", "Uploads"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "upload-offset/upload-length headers"}}},
            "patch": {"summary": "Append resumable upload chunk", "description": "Requires the authoritative `upload-offset` header; mismatches return 409 so clients can resume safely.", "tags": ["Files", "Uploads"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "upload-offset", "in": "header", "required": true, "schema": {"type": "integer"}}], "responses": {"200": {"description": "Updated/completed session"}, "409": {"description": "Offset mismatch or already complete"}}},
            "delete": {"summary": "Abandon resumable upload", "tags": ["Files", "Uploads"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"204": {"description": "Deleted"}}}
        },
        "/api/buckets/{name}/files/{id}": {
            "get": {"summary": "Download file", "description": "Supports HTTP Range requests and public buckets/file tokens.", "tags": ["Files"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "token", "in": "query", "schema": {"type": "string"}}, {"name": "Range", "in": "header", "schema": {"type": "string"}}], "responses": {"200": {"description": "File bytes"}, "206": {"description": "Partial bytes"}}},
            "head": {"summary": "File metadata headers", "tags": ["Files"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Content-Length/Type and Accept-Ranges"}}},
            "delete": {"summary": "Delete file", "tags": ["Files"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"204": {"description": "Deleted"}}}
        },
        "/api/buckets/{name}/files/{id}/thumb": {"get": {"summary": "Resize image", "tags": ["Files", "Images"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "width", "in": "query", "schema": {"type": "integer"}}, {"name": "height", "in": "query", "schema": {"type": "integer"}}], "responses": {"200": {"description": "JPEG image"}}}},
        "/api/buckets/{name}/files/{id}/token": {"post": {"summary": "Issue protected-file token", "tags": ["Files"], "parameters": [{"name": "name", "in": "path", "required": true, "schema": {"type": "string"}}, {"name": "id", "in": "path", "required": true, "schema": {"type": "string"}}], "responses": {"200": {"description": "Token"}}}}
    }).as_object().unwrap().clone()
}
