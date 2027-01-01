# 10 — Implementation Plan

Delivered phases:

1. **Core storage** — SQLite schema, migrations, domain models, `AppError`.
2. **HTTP server** — auth, collections/records, files, dashboard embed, OpenAPI
   docs.
3. **Platform features** — realtime, webhooks, cron, vault, cache, pub/sub,
   notifications.
4. **Surfaces** — MCP stdio/HTTP, KV TCP server, DBML crate.
5. **Ecosystem** — `@open.base/sdk` (Rust + WASM), landing/docs site, demo app,
   Docker image, release pipeline.

Future candidates: read replicas/backup commands, additional auth providers,
plugin hooks.
