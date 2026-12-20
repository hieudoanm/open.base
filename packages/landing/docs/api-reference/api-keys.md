# API keys API

Scoped API keys authenticate machine clients as their owning user while adding
an additional scope check. Normal RBAC and row-level record rules still apply —
a key can never exceed its owner's permissions.

Base: `/api/api-keys` — user JWT required. API keys themselves cannot create,
list or revoke API keys.

## `POST /api/api-keys`

```json
{
  "name": "ci-deploy",
  "scopes": ["records:read", "records:write", "files:read"],
  "expires_in_days": 90
}
```

**Response `201`**

```json
{
  "id": "...",
  "prefix": "obk_abcd",
  "plaintext": "obk_abcd...",
  "scopes": ["records:read", "records:write", "files:read"]
}
```

`plaintext` is returned only once. The database stores a SHA-256 hash. An empty
`scopes` array creates a full-access `*` key; prefer narrower scopes.

Supported scope families include `records`, `collections`, `files`, `cache` and
`functions` with `:read`/`:write` actions, plus `functions:invoke`, category
wildcards such as `records:*`, action wildcards such as `read`, and
`admin`/`"*"` for full user-equivalent access.

## `GET /api/api-keys`

Lists key metadata for the authenticated user: id, name, prefix, scopes, expiry,
revocation and last-use timestamps. Plaintext is never included.

## `DELETE /api/api-keys/{id}`

Revokes a key. `204` on success; `404` when absent or owned by another user.

## Using a key

```http
Authorization: Bearer obk_...
```

Keys expire at `expires_at` when configured, are rejected after revocation, and
record `last_used_at`. A request whose path requires a missing scope receives
`403` even when the owning user would otherwise be authorized.
