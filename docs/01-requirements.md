# 01 — Requirements

## Functional requirements

- **FR-1** Email/password auth with JWT sessions (`/api/auth/*`).
- **FR-2** Schema-less collections and records with CRUD + filtering over HTTP
  and MCP.
- **FR-3** File buckets for uploads under `uploads/`.
- **FR-4** Realtime: WebSocket and SSE channels per collection.
- **FR-5** Webhooks and cron jobs for automation.
- **FR-6** Encrypted secrets vault (`secrets.key`), cache, pub/sub,
  notifications.
- **FR-7** Embedded admin dashboard served from the same binary (`rust-embed`).
- **FR-8** OpenAPI docs at `/api/docs`.
- **FR-9** MCP server exposing DB operations as tools (stdio, `--http`, optional
  `--kv` proxy mode).
- **FR-10** DBML → SQL/Mermaid/SVG converter (`open-base db`, `/api/dbml/*`).
- **FR-11** Redis-style KV TCP server (`open-base kv`) shared `CacheStore`.
- **FR-12** `@open.base/sdk` client SDK (Rust native + WASM JS facade).

## Non-functional requirements

- **NFR-1** Single binary, zero external services; SQLite is the only store.
- **NFR-2** Acyclic crate graph: `open-base-core` ← `open-base-server` /
  `open-base-kv`; `open-base-mcp` depends on `open-base-core` only.
- **NFR-3** Secrets never logged; vault encrypted at rest with `secrets.key`.
- **NFR-4** `make all` (fmt + clippy + test + release) must pass.
