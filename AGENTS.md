# AGENTS.md — OpenBase

Single-binary Back-end as a Service written in Rust — auth, a schema-less
document database on SQLite, file buckets, realtime (WebSocket + SSE), webhooks,
cron jobs, an encrypted secrets vault, cache, pub/sub, notifications, an
embedded admin dashboard, OpenAPI docs and an MCP server. Inspired by PocketBase
and Supabase; see the feature comparison in [`README.md`](./README.md).

## Layout

| Path                        | What it is                                                                                                                                                                   |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `crates/open-base-core`     | Storage layer: `db/` (schema, migrations, all SQL, split by domain) + `models/` (wire types, `AppError`, split by domain). See `crates/open-base-core/AGENTS.md`.            |
| `crates/open-base-kv`       | Key-value store: shared `CacheStore` (typed ops) + `kvproto` (Redis-style TCP for `open-base kv`). See `crates/open-base-kv/AGENTS.md`.                                      |
| `crates/open-base-dbml`     | DBML parser + SQL/Mermaid/SVG generators — powers `open-base db`, `/api/dbml/*`, `open_base_dbml_*` MCP tools. See `crates/open-base-dbml/AGENTS.md`.                        |
| `crates/open-base-server`   | Everything HTTP: feature modules + `app.rs` (router, embedded dashboard via `rust-embed`, `serve_http`). See `crates/open-base-server/AGENTS.md`.                            |
| `crates/open-base-mcp`      | MCP stdio server (newline-delimited JSON-RPC 2.0) exposing the DB as tools. See `crates/open-base-mcp/AGENTS.md`.                                                            |
| `crates/open-base-sdk`      | `@open-base/sdk` — Rust client SDK (native + `wasm32-unknown-unknown`) with a `#[wasm_bindgen]` JS facade; `wasm-pack build` → `pkg/`. See `crates/open-base-sdk/AGENTS.md`. |
| `crates/open-base`          | Thin binary: `open-base` / `open-base serve` → HTTP, `open-base mcp serve` → MCP.                                                                                            |
| `.github/workflows/ci.yaml` | Pages deploy + release binary jobs.                                                                                                                                          |
| `packages/landing`          | Next.js + Tailwind landing page **and** docs site (`/docs/*`) → GitHub Pages. See `packages/landing/AGENTS.md`.                                                              |
| `packages/apps/cross/tauri` | `@open-base/tauri` — live demo SPA (Next.js + Tailwind + DaisyUI) exercising the SDK via `workspace:*`. `npm run dev` → :3001. See `packages/apps/cross/tauri/AGENTS.md`.    |

## Commands

```bash
cargo build --workspace          # debug build
cargo test --workspace           # all tests (unit + integration)
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
make all                         # fmt-check + clippy + test + release build
```

JS workspace (`packages/{landing,app}` + `crates/open-base-sdk` — pnpm +
Turborepo):

```bash
pnpm install        # workspace install (never npm install — pnpm manages it)
pnpm dev            # turbo run dev → landing :3000 + app :3001
pnpm build          # turbo run build (sdk wasm pkg + both Next apps)
pnpm lint           # turbo run lint
pnpm test           # turbo run test (vitest)
pnpm typecheck      # turbo run typecheck
pnpm format         # turbo run format (prettier --write)
```

Run locally: `cargo run -p open-base -- serve` (or
`./target/release/open-base`). Data lives in `$OPEN_BASE_DATA` (default
`~/.open-base`): `data.db`, `secrets.key`, `uploads/`.

## Conventions

- **Rust 2024 edition**, `rust-version = 1.91`-era toolchain; let-chains are
  used.
- Dependency versions are pinned with `=` in crate manifests — match that style
  when adding deps; prefer versions published >7 days ago.
- Errors are explicit: libraries return typed errors (`models::AppError` maps to
  HTTP statuses); no silent `unwrap()` on I/O or external input.
- `open-base-core` must not depend on `open-base-server`/`open-base-kv`;
  `open-base-server` owns all axum handlers; `open-base-mcp` depends on
  `open-base-core` only. Keep the dependency graph acyclic.
- New HTTP features: add the module under `crates/open-base-server/src/`,
  declare it `pub mod` in `lib.rs`, register routes in `app.rs`.
- Unit tests live in per-module `tests/` directories next to the code
  (`src/db/tests/`, `src/app/tests/`, …); the `crates/open-base/tests/api/`
  suite builds the real binary end-to-end. Keep files ≲200 lines.
- Env vars: `PORT`, `OPEN_BASE_DATA`, `JWT_SECRET`, `OPEN_BASE_SECRETS_KEY`.
  Rebrand-safe: never reintroduce `BACKBONE_*` names.
- Do not commit secrets, `data.db`, or `target/`.

## Validation

- `make all` (fmt-check + clippy + test + release build) is the full local gate.
