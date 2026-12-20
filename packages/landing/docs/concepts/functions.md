# Edge functions

OpenBase embeds a QuickJS JavaScript runtime in the server binary — no Node,
Deno or sidecar. Functions are useful extensions rather than untrusted arbitrary
compute: every host capability is explicit and deny-by-default.

## Execution model

An admin stores JavaScript source. Invocation evaluates it in a fresh QuickJS
runtime and calls `handler(ctx)` or `main(ctx)`:

```js
function handler({ input, auth }) {
  return { input, user: auth?.email ?? null };
}
```

Each invocation gets memory/stack limits, a wall-clock interrupt timeout, no
filesystem/process access and no ambient network. Results must be JSON
serializable. Invocation policy is per function: `public`, `authenticated` or
`admin`.

Functions can run synchronously or in the background:

- `POST /api/functions/{name}` waits for the result.
- `POST /api/functions/{name}/async` returns an invocation id immediately.
- Logs record status, input, result/error, duration and caller.

## Controlled host bindings

Capabilities are configured on the function:

- `allow_fetch` + `fetch_hosts` — restricted outbound HTTP(S).
- `allow_write` — record/cache/storage mutation operations.
- `allow_secrets` — plaintext secret lookup.

When enabled, the runtime exposes:

```js
openbase.records.list /
  get /
  create /
  update /
  delete openbase.collections.list /
  get;
openbase.cache.get / set / delete openbase.secrets.get;
openbase.storage.list / read / write / delete fetch(url, options);
```

Host operations execute inside the Rust sandbox boundary. Fetch only permits
credential-free HTTP(S) URLs, enforces the host allowlist, uses a 10-second
timeout and caps responses at 1 MiB. Secrets never become visible merely because
JavaScript is stored in the database — the function must explicitly have the
secrets capability.

## Appropriate uses

Good fits include validation/enrichment, webhook adaptation, small workflow
automation, cache/storage coordination and internal API composition. It is not a
replacement for a full TypeScript/npm edge runtime: there are no npm imports,
timers or unbounded network access. That constraint is deliberate and keeps the
single-binary security/operations model simple.
