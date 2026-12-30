# 09 — Testing Strategy

- **Unit tests** live in per-module `tests/` dirs next to the code
  (`src/db/tests/`, `src/app/tests/`, …); files kept ≲200 lines.
- **End-to-end** — `crates/open-base/tests/api/` builds the real binary and
  exercises the HTTP surface.
- **Crate isolation** — dependency rules (core ← server/kv; mcp ← core) are
  enforced by the acyclic graph and clippy.
- **JS side** — Vitest for landing/app; SDK WASM covered through
  `packages/apps/cross/tauri`.
- **Gate** — `make all` = fmt-check + clippy `-D warnings` + tests + release
  build; `cargo test --workspace` must be green.
