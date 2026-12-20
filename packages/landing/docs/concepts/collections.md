# Collections & records

Collections are OpenBase's document-database primitive: PocketBase-like dynamic
collections stored in SQLite, with typed schema columns where you want them and
JSON flexibility where you do not.

## Schema format

A schema is a flat object mapping field names either to a compact type string or
rich metadata:

```json
{
  "title": {
    "type": "string",
    "required": true,
    "unique": true,
    "index": true,
    "default": "untitled"
  },
  "author": {
    "type": "relation",
    "relation": "users",
    "required": true
  },
  "secret_note": {
    "type": "string",
    "read_rule": "author = @request.auth.id",
    "write_rule": "@request.auth.role = 'admin'"
  },
  "tags?": "array"
}
```

Types: `string`, `number`, `integer`, `boolean`, `array`, `object`, `email`,
`url`, `relation`. A `?` suffix remains valid compact optional syntax.

## Constraints, indexes and relations

Rich schema fields map to real SQLite behavior:

- `required` / `default` — applied before validation.
- `unique` — duplicate writes conflict.
- `index` — schema-managed SQLite indexes.
- `relation` — validates that referenced records exist and powers predictable
  `?expand=` behavior.
- `read_rule` / `write_rule` — field-level access control evaluated with the
  same filter language as row rules. Protected fields are masked from API and
  realtime responses.

Fields not declared in the schema remain in the record's JSON document, so the
system keeps document-database flexibility. `{}` means schemaless.

## Records

A record is `{ id, data, created_at, updated_at }`. Validation lives in the
storage layer, so REST, batch operations, imports, MCP tools and function host
bindings cannot bypass constraints.

`PATCH` recursively merges partial data. `PUT` replaces the complete document.
Use `PATCH` for normal client edits and `PUT` only when replacing the whole
record is intentional.

## Listing, filtering and search

`GET /api/collections/{name}/records` supports pagination plus:

- `filter` — PocketBase-style expressions over nested fields and auth context.
- `sort` — comma-separated fields with `-` for descending.
- `expand` — relation resolution into `data.expand_<field>`.
- `search` — SQLite FTS5 full-text search for schema-backed text content, with
  substring fallback for schemaless data.

## Rules and permissions

RBAC decides whether a user may access a collection at all (`viewer`, `editor`,
`admin`). Collection row rules then decide which rows/actions are visible:
`list_rule`, `view_rule`, `create_rule`, `update_rule` and `delete_rule`.
Realtime broadcasts enforce both layers per recipient, not just at subscription
time.

## Migrations and generated types

Admins can export versioned collection snapshots with seed records, apply them
repeatedly to other environments, and generate TypeScript wire types from the
same schemas. This is intentionally lightweight compared with a full SQL
migration framework but covers development, preview seeding and type-safe client
workflows.
