# Admin & ops API

Miscellaneous operational endpoints — backup, portability, and docs.

## `GET /api/health`

Liveness probe. **No auth.**

```json
{ "status": "ok" }
```

## `GET /api/backup`

Download a consistent copy of the SQLite database.

- Requires `admin` role on `*` (global admin).
- Response: `application/octet-stream` SQLite file
  (`open-base-backup-<uuid>.db`), suitable for `sqlite3` inspection or restoring
  into `OPEN_BASE_DATA/data.db` while the server is stopped.

```sh
curl http://localhost:8080/api/backup -H "$AUTH" -o backup.db
```

## `GET /api/export` — portability export

JSON document with **all** collections, records, buckets, and file metadata:

```json
{
  "collections": [...],
  "records": { "posts": [ ... ], "...": [ ... ] },
  "buckets": [...],
  "files": [...]
}
```

Requires auth. Does **not** include file bytes — pair with a filesystem backup
of `OPEN_BASE_DATA/files/` for a full export.

## `POST /api/import` — portability import

Accepts the same `ExportData` shape (every field optional — partial payloads are
fine). Query param `?skip_existing=true|false`:

- `skip_existing=true` — conflicting ids are skipped, import continues.
- `skip_existing=false` (**default**) — first conflict aborts with `409`.

```sh
curl -X POST 'http://localhost:8080/api/import?skip_existing=true' \
  -H "$AUTH" -H 'Content-Type: application/json' \
  -d @export.json
```

## Versioned schema migrations and seeds

Admin-only migration endpoints provide repeatable collection snapshots and
seed-data application without replacing unrelated records.

### `GET /api/migrations/export?name=<name>`

Returns a versioned migration document:

```json
{
  "version": 1,
  "name": "migration",
  "collections": [],
  "records": { "posts": [] },
  "created_at": "..."
}
```

`collections` contains schema/rule definitions. `records` is seed data keyed by
collection name.

### `POST /api/migrations/apply`

Applies a migration document. Collections are created or updated; seed records
whose ids already exist are skipped. A content hash is stored so applying the
same migration twice is a no-op. Response:

```json
{
  "collections_created": 1,
  "collections_updated": 0,
  "seed_records": 12,
  "migration_id": "...",
  "already_applied": false
}
```

### `GET /api/migrations`

Lists applied migration ids, names, versions, hashes and timestamps.

## TypeScript type generation

`GET /api/types/typescript` (admin) generates TypeScript interfaces from the
current collection schemas:

```json
{ "typescript": "export interface PostsRecord { ... }" }
```

Use schema metadata (`required`, `relation`, field types) to produce accurate
optional fields and relation references. Generated types are wire types rather
than a substitute for runtime validation.

## `GET /api/openapi.json`

OpenAPI 3 document describing the API surface.

## `GET /api/docs` (and `/api/docs/`)

Swagger UI pointed at `/api/openapi.json`.

## `GET /` and static assets

Any unmatched path falls through to the embedded admin dashboard
(`crates/open-base-server/public/`): `index.html`, `styles.css`, and the
HTMX/Mustache assets it references. See
[Admin dashboard](../guides/admin-dashboard.md).
