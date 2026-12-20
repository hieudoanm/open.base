# Buckets & files

Buckets are named object containers comparable to PocketBase/Supabase Storage,
implemented with local filesystem bytes plus SQLite metadata.

## Bucket and file metadata

Buckets have `name`, `is_public` and timestamps. File records include immutable
`id`, original `filename`, `mime_type`, byte `size`, logical `path` (for example
`/images/`), arbitrary JSON `metadata` and timestamps. Object identity stays the
file id; paths are organizational metadata rather than mutable object keys.

## Uploads

Direct multipart uploads are suitable for files up to the 10 MiB request cap.
Optional multipart `path` and `metadata` fields are stored with the file.

Resumable upload sessions support chunked/retryable uploads:

1. create a session with filename, MIME type, total size, path and metadata;
2. append chunks at the server-reported `upload-offset`;
3. retry safely after failures — a `409` means refresh the offset and resume;
4. the final chunk atomically creates the file record and completes the session.

This follows the useful part of the TUS model without requiring a separate
upload service.

## Downloads

Downloads support `HEAD` metadata and HTTP `Range` requests with correct
`206`/`Content-Range` behavior. Media clients can stream and resume; cache
validators can inspect size/type without downloading bytes.

Public buckets allow unauthenticated downloads. Protected buckets use normal
bearer auth or short-lived file tokens, optionally bound to a record's
`view_rule`.

## Image resizing

`/thumb` generates JPEG renditions for JPEG/PNG/WebP/GIF inputs. `width` and
`height` query parameters control the bounding box, so clients can request
avatars and previews without a separate image service.
