# Functions API

Concepts: [Edge functions](../concepts/functions.md)

Base: `/api/functions`. Management and log endpoints require admin. Invocation
is controlled per function by `invocation_policy`.

## Function model

```json
{
  "name": "double",
  "code": "function handler(ctx) { return { value: ctx.input.n * 2 }; }",
  "invocation_policy": "authenticated",
  "timeout_ms": 5000,
  "allow_fetch": false,
  "allow_write": false,
  "allow_secrets": false,
  "fetch_hosts": ""
}
```

Policies:

- `public` — anyone may invoke.
- `authenticated` — any valid user/API-key bearer token may invoke.
- `admin` — only global admins may invoke.

Capabilities are deny-by-default:

- `allow_fetch` enables the sandboxed `fetch()` binding.
- `fetch_hosts` is a comma-separated allowlist (`api.example.com`,
  `*.example.com`, or `*`).
- `allow_write` enables record/cache/storage mutation bindings.
- `allow_secrets` enables plaintext secret lookup.
- `timeout_ms` interrupts runaway JavaScript.

## `GET /api/functions`

List stored functions. **Admin only.**

## `POST /api/functions`

Create or replace a function. **Admin only.** Body is the function model above;
missing policy/capability fields use the safe defaults.

## `POST /api/functions/{name}` — synchronous invoke

```json
{ "input": { "n": 21 } }
```

The handler receives:

```js
{
  input: { n: 21 },
  auth: { user_id: '...', email: '...' } // or null
}
```

Response:

```json
{ "result": { "value": 42 } }
```

Every invocation is recorded with input/result/error, duration, status and
caller id.

## `POST /api/functions/{name}/async` — background invoke

Returns `202`:

```json
{ "id": "invocation-id", "status": "running" }
```

Execution continues in the background and the invocation row is updated when it
finishes.

## `GET /api/function-invocations/{id}`

Poll one invocation. The invoking user may read their own invocation; admins may
read all.

## `GET /api/functions/{name}/logs`

Recent execution logs. **Admin only.** Each row includes `status` (`running`,
`success`, `error`), serialized input/result/error, duration and timestamps.

## `DELETE /api/functions/{name}`

Delete a function. **Admin only.**

## JavaScript host bindings

The embedded QuickJS runtime exposes a synchronous `openbase` object plus a
restricted `fetch` global:

```js
function handler({ input, auth }) {
  const row = openbase.records.create('audit', {
    actor: auth?.email ?? 'anonymous',
    input,
  });
  openbase.cache.set('last-audit', row.id, 300);
  const secret = openbase.secrets.get('external-api-token');
  const res = fetch('https://api.example.com/hook', {
    method: 'POST',
    headers: { authorization: `Bearer ${secret}` },
    body: JSON.stringify(row.data),
  });
  return { status: res.status };
}
```

Available namespaces:

- `openbase.collections.list/get`
- `openbase.records.list/get/create/update/delete`
- `openbase.cache.get/set/delete`
- `openbase.secrets.get`
- `openbase.storage.list/read/write/delete`
- `fetch(url, { method, headers, body })` — HTTP(S), 10s timeout, 1 MiB response
  cap, credential-free URLs only, host allowlist enforced

Host operations are synchronous because the embedded runtime is intentionally
small and isolated. Every invocation receives a fresh QuickJS runtime with
memory/stack limits and a wall-clock interrupt timeout.
