# OpenBase Studio

Supabase/PocketBase-style control plane and live demo for the
[OpenBase](../../../README.md) BaaS — Next.js + Tailwind CSS + DaisyUI, powered
by [`@open-base/sdk`](../../../crates/open-base-sdk), the Rust SDK compiled to
WASM (`workspace:*` dependency).

## Demo gallery

Captured from the production build running against a seeded local OpenBase
server. The screenshots exercise real data, delivery logs, realtime events and
SDK-backed workflows rather than static mocks. Every frame is normalized to
1600×900 (16:9).

| Home                                                               | Sign in                                                            |
| ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| ![OpenBase demo home](screenshots/01-home.jpg)                     | ![OpenBase Studio sign in](screenshots/02-login.jpg)               |
| **Dashboard overview**                                             | **Auth users and RBAC**                                            |
| ![Dashboard overview](screenshots/03-dashboard-overview.jpg)       | ![Auth users and RBAC](screenshots/04-auth-users-rbac.jpg)         |
| **Record browser**                                                 | **Collection schema editor**                                       |
| ![Record browser](screenshots/05-records-browser.jpg)              | ![Collection schema editor](screenshots/06-collections-schema.jpg) |
| **File storage**                                                   | **Realtime subscriptions**                                         |
| ![File storage](screenshots/07-file-storage.jpg)                   | ![Realtime subscriptions](screenshots/08-realtime-events.jpg)      |
| **WebSocket connections**                                          | **Pub/Sub messages**                                               |
| ![WebSocket connections](screenshots/09-websocket-connections.jpg) | ![Pub/Sub messages](screenshots/10-pubsub-messages.jpg)            |
| **Notifications**                                                  | **Edge functions**                                                 |
| ![Notifications](screenshots/11-notifications.jpg)                 | ![Edge functions](screenshots/12-edge-functions.jpg)               |
| **Feature flags**                                                  | **Webhook deliveries**                                             |
| ![Feature flags](screenshots/13-feature-flags.jpg)                 | ![Webhook deliveries](screenshots/14-webhooks-deliveries.jpg)      |
| **Cron jobs**                                                      | **Cache operations**                                               |
| ![Cron jobs](screenshots/15-cron-jobs.jpg)                         | ![Cache operations](screenshots/16-cache.jpg)                      |
| **Secrets vault**                                                  | **Application logs**                                               |
| ![Secrets vault](screenshots/17-secrets-vault.jpg)                 | ![Application logs](screenshots/18-logs.jpg)                       |
| **Settings and backups**                                           | **Mobile responsive views**                                        |
| ![Settings and backups](screenshots/19-settings-backups.jpg)       | ![Mobile responsive views](screenshots/20-mobile-records.jpg)      |

## Features

- **Auth & RBAC** — register/sign in, anonymous users, OAuth start links, email
  OTP, MFA enrollment/challenge, email verification, password reset, managed
  users, user rules, impersonation and permission grants.
- **Database** — collection schema/rules editor with templates, record browser
  with search/filter/sort/expand/pagination, JSON create/update/delete,
  import/export and DBML conversion.
- **Storage** — bucket CRUD, multipart upload, file inspection, protected-file
  tokens and download links.
- **Realtime** — collection subscriptions with filters, presence state,
  WebSocket connection audit, direct/broadcast messaging, pub/sub topics and
  notifications.
- **Platform** — edge-function editor/invoker, feature-flag targeting and
  evaluation, webhooks with delivery logs, cron jobs with execution history,
  Redis-style cache operations and encrypted secrets.
- **Operations** — server health, API explorer, application logs, settings,
  manual/scheduled backups, OpenAPI links and transferable JSON exports.

Every feature area is a real routed page under `/dashboard/*` (not a tab-only
SPA), so pages are linkable and browser navigation works naturally.

## Run

```bash
# 1. SDK must be built once
pnpm --filter @open-base/sdk build   # wasm-pack → crates/open-base-sdk/pkg/

# 2. OpenBase server (any data dir)
OPEN_BASE_DATA=/tmp/open-base-demo PORT=8090 JWT_SECRET=dev ./target/debug/open-base serve

# 3. Demo app
cd packages/apps/cross/tauri && pnpm install && pnpm dev       # http://localhost:3001
```

Configure the server URL with `NEXT_PUBLIC_OPEN_BASE_URL` (default
`http://localhost:8090`).

> **Note:** there is no bootstrap superuser — the first account you register has
> no permissions. Grant yourself admin once via curl:

```bash
TOKEN=$(curl -s -X POST localhost:8090/api/auth/login \
  -H 'Content-Type: application/json' \
  -d '{"email":"you@x.dev","password":"pw"}' | jq -r .token)
UID=$(curl -s localhost:8090/api/auth/me -H "Authorization: Bearer $TOKEN" | jq -r .id)
curl -X POST localhost:8090/api/permissions -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' \
  -d "{\"user_id\":\"$UID\",\"collection\":\"*\",\"role\":\"admin\"}"
```

## Scripts

```bash
npm run dev          # next dev -p 3001
npm run build        # production build
npm run lint         # eslint (eslint-config-next)
npm run format       # prettier --write
npm run typecheck    # tsc --noEmit
npm test             # vitest
```

## Desktop (Tauri)

The Studio also ships as a desktop app via the Tauri shell in `src-tauri/`:

```bash
pnpm tauri:dev     # webview shell against next dev on :3001
pnpm tauri:build   # production bundle, frontend from the static export in out/
```

The shell is thin — all behaviour lives in the SPA. The app still requires a
running OpenBase server; in the desktop shell there is no same-origin backend,
so set `NEXT_PUBLIC_OPEN_BASE_URL` to the server URL at build time.

## Docker

The root `Dockerfile` packages the `open-base` server binary; the Studio static
export in `out/` is served by the server itself.
