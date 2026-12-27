# packages/apps — open.base applications

Web console for the back-end-as-a-service binary — auth, database, files,
realtime, webhooks, cron, secrets and MCP.

## Platforms

| Path          | App                   | Status |
| ------------- | --------------------- | ------ |
| [`web`](web/) | Next.js admin console | active |

Future platforms slot in as sibling directories — `apps/mobile/…`,
`apps/desktop/<toolkit>/` — without touching shared logic.

## Conventions

- Apps consume the shared Rust crates in [`crates/`](../../crates/) by path
  dependency; domain logic lives there, never in the clients.
- Desktop packaging artifacts (`.app` bundles, DMGs, installers) are built
  per-app and published through the repo's release automation.
- Branding comes from the canonical sources in
  [`assets/branding/`](../../../assets/branding/) — never hand-edit generated
  icons or hand-draw replacements.
- No telemetry or analytics in any client.

## See also

- [`crates/`](../../crates/) — the shared Rust workspace
- [`docs/04-architecture.md`](../../../docs/04-architecture.md) — how apps,
  shared logic and the landing site fit together
- [`packages/landing/`](../landing/) — the product landing site
