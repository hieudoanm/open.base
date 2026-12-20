# Files API

Concepts: [Buckets & files](../concepts/buckets-and-files.md)

Base: `/api/buckets/{name}/files` — RBAC `viewer` to read, `editor`+ to
upload/delete. Requests need a JWT unless the bucket is public or a file token
is used.

## `POST /api/buckets/{name}/files` — direct upload

`multipart/form-data` with a file field plus optional metadata fields:

```sh
curl -X POST http://localhost:8080/api/buckets/assets/files \
  -H "Authorization: Bearer $TOKEN" \
  -F 'file=@photo.png' \
  -F 'path=/images/' \
  -F 'metadata={"alt":"Product photo"}'
```

- Max direct body size: 10 MiB.
- `path` is logical folder metadata such as `/images/`; it does not change the
  immutable file id.
- `metadata` is arbitrary JSON stored with the file.
- `mime_type` uses the multipart content type with binary sniffing fallback.

**Response `201`** — `FileRecord` including `id`, `bucket`, `filename`,
`mime_type`, `size`, `path`, `metadata` and timestamps.

## Resumable multipart/chunked uploads

Use upload sessions for unreliable networks, retries or large browser uploads.
Chunks may be raw binary or multipart and the server reports the authoritative
offset.

### `POST /api/buckets/{bucket}/uploads`

```json
{
  "filename": "video.mp4",
  "mime_type": "video/mp4",
  "total_size": 10485760,
  "path": "/videos/",
  "metadata": {}
}
```

**Response `201`** — `UploadSession` with `id`, `offset: 0` and
`status: "uploading"`.

### `PATCH /api/buckets/{bucket}/uploads/{id}`

Headers:

```http
upload-offset: 0
content-type: application/offset+octet-stream
```

Body is the next chunk. The server returns the updated session. An offset
mismatch returns `409`; fetch/HEAD the session and resume from its `offset`,
which makes retries idempotency-safe. When the final byte is written the temp
file is atomically moved into bucket storage, a `FileRecord` is created and the
session becomes `status: "complete"` with `file_id`.

### Upload-session inspection/cleanup

- `GET /api/buckets/{bucket}/uploads/{id}` — session JSON.
- `HEAD /api/buckets/{bucket}/uploads/{id}` — `upload-offset`, `upload-length`
  and `x-openbase-upload-status` headers.
- `DELETE /api/buckets/{bucket}/uploads/{id}` — abandon an incomplete upload.

Sessions are owned by their creator; other users receive `404`.

## `GET /api/buckets/{name}/files` — list

**Query**: `page`, `per_page` and optional `path` (exact logical-folder match).

**Response `200`**

```json
{
  "files": [
    {
      "id": "...",
      "filename": "photo.png",
      "path": "/images/",
      "metadata": { "alt": "Product photo" }
    }
  ],
  "total": 1,
  "page": 1,
  "per_page": 20,
  "total_pages": 1
}
```

## `GET /api/buckets/{name}/files/{id}` — download

Streams bytes with the stored `Content-Type`. Supports:

- `Range: bytes=start-end` → `206` with `Content-Range` and partial bytes.
- `HEAD` → headers only, including `Accept-Ranges: bytes`, `Content-Length` and
  `Content-Type`.

This enables resumable downloads, media streaming and efficient metadata checks.

## `GET /api/buckets/{name}/files/{id}/thumb` — image resizing

Returns a JPEG rendition for JPEG/PNG/WebP/GIF inputs. Optional `width` and
`height` query parameters control the maximum dimensions; omitted dimensions
default to a 256px bounding box.

Examples:

```text
/api/buckets/assets/files/{id}/thumb?width=320&height=200
```

`400` for unsupported/non-image content.

## `DELETE /api/buckets/{name}/files/{id}`

Delete metadata + stored bytes. `204`.

## Public buckets & file tokens

- Buckets created with `"is_public": true` serve downloads without auth.
- Protected buckets accept an authenticated user or a short-lived token:

```text
POST /api/buckets/{bucket}/files/{id}/token
→ { "token": "...", "expires_in": 3600 }

GET /api/buckets/{bucket}/files/{id}?token=<token>
```

The token endpoint accepts optional `{ "collection", "record" }`; when present
the caller must pass that record's `view_rule`. The same `?token=` works for
`/thumb`.
