# OpenBase — Product Specification

Product strategy · Functional requirements · Architecture · Data model ·
Delivery roadmap

> This document is the product-strategy source. The normative implementation set
> is [`00`–`12`](#normative-documents). Where this document and the numbered
> documents disagree on implementation detail, the numbered documents govern.

## Normative documents

| #   | Document                                                 | Governs                                            |
| --- | -------------------------------------------------------- | -------------------------------------------------- |
| 00  | [`00-overview.md`](00-overview.md)                       | Product vision and scope                           |
| 01  | [`01-requirements.md`](01-requirements.md)               | Functional/non-functional requirements             |
| 02  | [`02-features.md`](02-features.md)                       | User-visible behaviour                             |
| 03  | [`03-user-stories.md`](03-user-stories.md)               | User goals and acceptance scenarios                |
| 04  | [`04-architecture.md`](04-architecture.md)               | Module boundaries, request lifecycle, crate graph  |
| 05  | [`05-data-model.md`](05-data-model.md)                   | Schema, collections, KV, secrets storage           |
| 06  | [`06-api-specification.md`](06-api-specification.md)     | REST contract, MCP tools, KV protocol              |
| 07  | [`07-ui-ux-design.md`](07-ui-ux-design.md)               | Admin dashboard, docs site, demo app UX            |
| 08  | [`08-tech-stack.md`](08-tech-stack.md)                   | Allowed technologies and dependency policy         |
| 09  | [`09-testing-strategy.md`](09-testing-strategy.md)       | Test layers, fixtures, acceptance criteria         |
| 10  | [`10-implementation-plan.md`](10-implementation-plan.md) | Phased delivery plan                               |
| 11  | [`11-deployment.md`](11-deployment.md)                   | CI, Docker, GitHub Pages, releases                 |
| 12  | [`12-operations.md`](12-operations.md)                   | Operations: backup, monitoring, security, rollback |

---

## 1. Product vision

OpenBase is a single-binary Backend-as-a-Service in Rust — auth, a schema-less
document database on SQLite, file buckets, realtime (WebSocket + SSE), webhooks,
cron jobs, an encrypted secrets vault, cache, pub/sub, notifications, an
embedded admin dashboard, OpenAPI docs and an MCP server. Inspired by PocketBase
and Supabase.

## 2. Target users

| Persona         | Primary need                             | Desired outcome                        |
| --------------- | ---------------------------------------- | -------------------------------------- |
| Indie developer | Backend without running Postgres/Auth.js | One binary, one data directory         |
| AI/LLM client   | Drive the backend as tools               | MCP stdio/HTTP server over the same DB |
| Ops-minded user | Self-host with Docker, own the data      | `docker run` + mounted volume          |

## 3. Scope and priorities

- **P0** — HTTP API, auth (JWT), collections/records, admin dashboard, SQLite
  persistence, MCP server.
- **P1** — Realtime (WS/SSE), webhooks, cron, secrets vault, KV store, DBML
  converter, SDK (`@open-base/sdk`), demo app.

## 4. Functional requirements

See [`01-requirements.md`](01-requirements.md).

## 5. User journeys

### Journey A — Spin up a backend

1. `cargo run -p open-base -- serve` (or
   `docker run … ghcr.io/hieudoanm/open.base`).
2. Register an admin, create a collection, insert records via REST or MCP.

### Journey B — Expose to an LLM

1. `open-base mcp serve` (stdio) or `--http` for remote clients.
2. Tools: `open_base_health`, `open_base_collections_*`, `open_base_records_*`,
   `open_base_export/import`, `open_base_dbml_*`, optional `open_base_kv_*`.

## 6. Application surface

| Surface                     | Purpose                                            |
| --------------------------- | -------------------------------------------------- |
| `open-base serve`           | HTTP API + embedded admin dashboard + OpenAPI docs |
| `open-base mcp`             | MCP stdio / streamable-HTTP server                 |
| `open-base db`              | DBML → SQL / Mermaid / SVG converter               |
| `open-base kv`              | Redis-style TCP key-value listener                 |
| `packages/landing`          | Marketing + `/docs` site → GitHub Pages            |
| `packages/apps/cross/tauri` | Live demo SPA exercising `@open-base/sdk`          |

## 7. Technical architecture

See [`04-architecture.md`](04-architecture.md) .

## 8. Current implementation status

All P0/P1 features implemented; Rust workspace of six crates plus the JS
workspace (landing, demo app, SDK WASM facade). `make all` is the release gate.

## 9. Non-functional requirements

See [`01-requirements.md`](01-requirements.md).

## 10. Design and UX

See [`07-ui-ux-design.md`](07-ui-ux-design.md).

## 11. Testing strategy

See [`09-testing-strategy.md`](09-testing-strategy.md).

## 12. Deployment

See [`11-deployment.md`](11-deployment.md) and
[`12-operations.md`](12-operations.md).

## 13. Contributing

See [`CONTRIBUTING.md`](../CONTRIBUTING.md) and [`AGENTS.md`](../AGENTS.md).

## 14. License

See [LICENSE](../LICENSE) (MIT).
