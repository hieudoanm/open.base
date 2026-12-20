# Records API

Concepts: [Collections & records](../concepts/collections.md)

Base: `/api/collections/{name}/records` — RBAC `viewer` to read, `editor` to
write (`admin` satisfies both via the role rules).

## `GET /api/collections/{name}/records`

List records with pagination and search.

**Query**

| Param      | Default | Range                                        |
| ---------- | ------- | -------------------------------------------- |
| `page`     | `1`     | ≥ 1                                          |
| `per_page` | `20`    | `1..=100`                                    |
| `search`   | `""`    | FTS5 full-text search over indexed text/data |
| `filter`   | —       | PocketBase-style expression                  |
| `sort`     | —       | comma-separated fields                       |
| `expand`   | —       | comma-separated relations                    |

**`filter`** — expression over record fields and `@request.auth.*`:

```
status = 'published' && views > 10
owner = @request.auth.id || @request.auth.role = 'admin'
title ~ 'rust' || !draft
```

Operators: `=`, `!=`, `>`, `>=`, `<`, `<=`, `~`/`!~` (case-insensitive
contains), `&&`, `||`, `!`, parentheses. Literals: `'str'`, numbers,
`true`/`false`/`null`. Dot paths reach nested objects (`author.role`).

**`sort`** — `field,-other`: `-` prefix = descending; missing values sort last.
e.g. `sort=-created,title`.

**`search`** — when the collection has schema text fields, OpenBase maintains a
SQLite FTS5 index and evaluates the query with ranked full-text matching. It
falls back to the legacy substring scan for schemaless/non-indexable data.

**`expand`** — fetches related records. Fields declared with
`{"type":"relation","relation":"target"}` are validated against the target
collection and expanded into `data.expand_<field>`; legacy `"collection:id"`
values remain supported.

**Response `200`**

```json
{
  "records": [ { "id": "...", "data": {...},
                 "created_at": "...", "updated_at": "..." } ],
  "total": 42, "page": 1, "per_page": 20, "total_pages": 3
}
```

## `POST /api/collections/{name}/records`

Create a record.

**Body**

```json
{ "id": "optional-custom-id", "data": { "title": "Hello", "views": 0 } }
```

`data` is validated against the collection schema. Defaults are applied first,
then required fields, types, relation targets, unique values and field-level
write rules are enforced. `id` may be omitted (UUID generated).

**Response `201`** — the created `Record`.

Fires `record.create` webhook.

## `GET /api/collections/{name}/records/{id}`

Fetch one record. `404` if missing.

## `PATCH /api/collections/{name}/records/{id}`

**Partially merges** fields into the existing `data` object. Nested objects are
merged recursively; omitted fields are preserved.

```json
{ "data": { "views": 10 } }
```

## `PUT /api/collections/{name}/records/{id}`

**Replaces** the complete `data` document and revalidates the full schema. Use
`PUT` when the client intentionally owns the whole object; use `PATCH` for
normal partial edits.

Both operations enforce schema validation, unique constraints, relation targets
and field write rules, and fire `record.update` webhooks.

## `DELETE /api/collections/{name}/records/{id}`

Delete a record. `204`. Fires `record.delete` webhook.

## Errors

- `400` — schema validation failure (missing required field, wrong type)
- `404` — collection or record not found
- `403` — RBAC denies the role, or a collection record rule rejects access

## Record rules

Collections carry five optional rule expressions — `list_rule`, `view_rule`,
`create_rule`, `update_rule`, `delete_rule` — set via
`PATCH /api/collections/{name}`. Empty = allow; admins bypass. See
[Permissions](../concepts/permissions.md#record-rules).
