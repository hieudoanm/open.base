# crates/ — open.base Rust workspace

The Rust workspace behind open.base — the database server, storage engine, wire
protocol, DBML tooling and client SDK.

Members of the root Cargo workspace. Clients (CLI, desktop, extensions, landing)
never reimplement shared logic — they consume these crates.

| Crate                                   | Kind                 | Purpose                                                                                                                                     |
| --------------------------------------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| [`open-base`](open-base/)               | binary (`open-base`) | OpenBase - Back-end as a Service in a single binary                                                                                         |
| [`open-base-core`](open-base-core/)     | library              | OpenBase core: SQLite storage layer, schema migrations and shared models                                                                    |
| [`open-base-dbml`](open-base-dbml/)     | library              | DBML parser and SQL/Mermaid/SVG generators for OpenBase                                                                                     |
| [`open-base-kv`](open-base-kv/)         | library              | OpenBase key-value store: shared cache store and the Redis-style TCP protocol (open-base kv)                                                |
| [`open-base-mcp`](open-base-mcp/)       | library              | OpenBase MCP server: expose collections and records as MCP tools over stdio                                                                 |
| [`open-base-sdk`](open-base-sdk/)       | library              | Rust client SDK for the OpenBase BaaS — auth, records, files, realtime, flags, functions, batch. Compiles to wasm32 for Node/browser usage. |
| [`open-base-server`](open-base-server/) | library              | OpenBase HTTP server: REST API, realtime streams, admin dashboard                                                                           |

## Layering

```
open-base        ──┐
open-base-kv     ──┤
open-base-mcp    ──┼─▶ open-base-core
open-base-server ──┘  (plus transitive dependents)
```

`open-base-core` owns the shared logic; consumers stay thin shells over it.

## Commands

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p open-base      # run the CLI
```
