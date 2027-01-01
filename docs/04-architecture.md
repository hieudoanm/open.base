# 04 — Architecture

- **`crates/open-base-core`** — storage layer only: `db/` (schema, migrations,
  all SQL split by domain) + `models/` (wire types, `AppError` → HTTP statuses,
  split by domain). Must not depend on server/kv crates.
- **`crates/open-base-kv`** — `CacheStore` (typed ops shared with server) +
  `kvproto` (Redis-style TCP for `open-base kv`).
- **`crates/open-base-dbml`** — DBML parser + SQL/Mermaid/SVG generators; powers
  `open-base db`, `/api/dbml/*` and `open_base_dbml_*` MCP tools.
- **`crates/open-base-server`** — everything HTTP: feature modules + `app.rs`
  (router, `rust-embed` dashboard, `serve_http`).
- **`crates/open-base-mcp`** — newline-delimited JSON-RPC 2.0 MCP server;
  depends on `open-base-core` only (stateless DBML tools need no DB).
- **`crates/open-base-sdk`** — `@open.base/sdk`: Rust client + `wasm_bindgen` JS
  facade (`wasm-pack build` → `pkg/`).
- **`crates/open-base`** — thin binary: `serve` (HTTP), `mcp serve`
  (stdio/`--http`/`--kv`), `db`, `kv`.
- **JS workspace** — `packages/landing` (site + docs),
  `packages/apps/cross/tauri` (demo SPA on `workspace:*` SDK).

---

## Topology

```
                 ┌──────────────────────────────────────────┐
   HTTP clients ─┤ open-base-server (axum)                     │
   MCP clients ──┤   ├─ feature modules (auth, collections,  │
   KV clients ───┤   │  files, realtime, webhooks, cron,     │
                 │   │  vault, cache, pubsub, notifications) │
                 │   └─ app.rs: router + rust-embed dashboard│
                 └───────┬──────────────────────────────────┘
                         │
              ┌──────────▼───────────┐
              │  open-base-core        │
              │  db/ (SQLite + SQL)  │
              │  models/ (AppError)  │
              └───────┬──────────────┘
        ┌─────────────┼──────────────┐
        │             │              │
  open-base-mcp    open-base-kv     open-base-dbml
  (JSON-RPC)     (CacheStore +  (DBML→SQL/Mermaid/SVG)
                 kvproto TCP)
        │
  open-base-sdk (@open.base/sdk: Rust + WASM JS facade)
```

## Request lifecycle

1. axum handler in a `open-base-server` feature module parses input.
2. Calls `open-base-core` storage functions (`db/` domain modules).
3. `models::AppError` maps failures to HTTP status; success serializes to the
   wire types in `models/`.

## Key decisions

- **Acyclic crates:** `open-base-core` knows nothing about HTTP/MCP/KV;
  `open-base-server` owns all axum handlers; `open-base-mcp` depends on core
  only — MCP tools reuse the same storage functions as HTTP.
- **Single embedded dashboard:** `rust-embed` ships the admin SPA inside the
  binary — one artifact, one port.
- **Shared KV:** `CacheStore` lives in `open-base-kv` so server cache/pub-sub
  and the `kv` TCP protocol operate on identical typed ops.
- **Stateless DBML:** `open-base-dbml` conversions need no database — usable
  from CLI, HTTP and MCP alike.

## Data layout (`$OPEN_BASE_DATA`)

`data.db` (all state), `secrets.key` (vault encryption), `uploads/` (files).
