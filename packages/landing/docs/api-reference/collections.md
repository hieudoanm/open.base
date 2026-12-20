# Collections API

Concepts: [Collections & records](../concepts/collections.md)

All endpoints require `Authorization: Bearer <token>` and RBAC `viewer` (or
higher) on the collection.

## `GET /api/collections`

List all collections.

**Response `200`** — array of:

```json
{ "name": "posts", "schema": "{...}", "created_at": "...", "updated_at": "..." }
```

## `POST /api/collections`

Create a collection.

**Body**

```json
{
  "name": "posts",
  "schema": "{\"title\":\"string\",\"views\":\"integer\",\"draft\":\"boolean\"}"
}
```

`schema` may be a JSON **string** or object (serialized to string by the
handler). Omit for schemaless. Both compact legacy fields and rich metadata
fields are supported:

```json
{
  "title": {
    "type": "string",
    "required": true,
    "unique": true,
    "index": true,
    "default": "untitled",
    "read_rule": "",
    "write_rule": "@request.auth.role = 'admin'"
  },
  "author": {
    "type": "relation",
    "relation": "users",
    "required": true
  },
  "tags?": "array"
}
```

Supported types are `string`, `number`, `integer`, `boolean`, `array`, `object`,
`email`, `url` and `relation`. A `?` suffix remains the compact optional-field
syntax. Rich fields can declare `required`, `unique`, `index`, `default`,
`relation`, `read_rule` and `write_rule`. Schema-managed SQLite indexes and
unique constraints are created automatically; field rules use the same filter
language as collection record rules.

**Response `201`** — the created `Collection`.

Fires `collection.create` webhook.

## `GET /api/collections/{name}`

Fetch one collection. `404` if missing.

## `PATCH /api/collections/{name}`

Update the schema.

**Body**

```json
{ "schema": "{\"title\":\"string\",\"slug?\":\"string\"}" }
```

Runs `migrate_collection_schema` — adds typed columns for new fields, drops
columns removed from the schema and recreates schema-managed indexes/unique
constraints. Existing values are coerced where SQLite can do so safely; export a
migration/backup before destructive schema edits.

## `DELETE /api/collections/{name}`

Delete the collection and its records. `204`.

Fires `collection.delete` webhook.
