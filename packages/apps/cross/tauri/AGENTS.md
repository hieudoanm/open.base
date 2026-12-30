# AGENTS.md — /app

`@open-base/app` — live demo SPA for the OpenBase BaaS: Next.js 16 (App Router)

- Tailwind CSS v4 + DaisyUI, powered by `@open-base/sdk` (`workspace:*`) — the
  Rust SDK in `crates/open-base-sdk` compiled to WASM. See the root
  [`AGENTS.md`](../../../AGENTS.md) and `packages/landing/AGENTS.md` for shared
  conventions.

## Layout

| Path                           | What it is                                                                 |
| ------------------------------ | -------------------------------------------------------------------------- |
| `src/app/page.tsx`             | Landing: feature cards + quickstart                                        |
| `src/app/login/page.tsx`       | Register/login, anonymous/OAuth/OTP, MFA challenge, password reset start   |
| `src/app/reset-password/`      | Password-reset completion page                                             |
| `src/app/verify-email/`        | Email-verification completion page                                         |
| `src/app/dashboard/layout.tsx` | Authenticated Studio shell + sidebar navigation                            |
| `src/app/dashboard/page.tsx`   | Overview page                                                              |
| `src/app/dashboard/[section]/` | Routed feature pages (`auth`, `records`, `functions`, `settings`, …)       |
| `src/app/globals.css`          | Tailwind + DaisyUI `open-base` theme (same palette as landing)             |
| `src/lib/open-base.ts`         | SDK singleton; token persisted under `open_base_demo_token`                |
| `src/lib/api.ts`               | Typed convenience wrapper over the SDK's authenticated generic HTTP facade |
| `src/lib/studio-nav.ts`        | Canonical Studio page ids, labels and hrefs — unit-tested                  |
| `src/lib/format.ts`            | Pure display helpers (`shortId`, `timeAgo`, `tryParseJson`) — unit-tested  |
| `src/components/dashboard/`    | Feature-page components plus shared DaisyUI primitives                     |

## Commands

```bash
npm run dev          # next dev -p 3001 (predev kills the port)
npm run build        # production build (prebuild rimrafs .next)
npm run lint         # eslint (eslint-config-next core-web-vitals + TS)
npm run format       # prettier --write
npm run typecheck    # tsc --noEmit
npm test             # vitest run (src/**/*.test.ts)
pnpm e2e:screenshots  # capture production screenshots into screenshots/ (run `pnpm build` first)
```

Requires a running server: `open-base serve` on `:8090` (override with
`NEXT_PUBLIC_OPEN_BASE_URL`). There is no bootstrap superuser — grant admin via
`POST /api/permissions` (see README for the curl). Run
`pnpm --filter @open-base/sdk build` (wasm-pack) before `pnpm dev`/`build`.

## Conventions

- **DaisyUI + Tailwind only** — same rules as landing: utilities in `className`,
  `data-theme="open-base"`, no custom CSS, no new fonts.
- All data access goes through `getOpenBase()` from `src/lib/open-base.ts` —
  never instantiate `OpenBase` elsewhere or fetch `/api/*` directly. For admin
  endpoints without a typed SDK sub-client, use `src/lib/api.ts`, which still
  delegates to the SDK's authenticated `http.request` transport.
- Keep the `*.wasm` Turbopack module rule in `next.config.ts` and the SDK
  package's side-effect marking intact — the wasm-bindgen initializer is a
  required module side effect, and removing either breaks browser startup.
- Feature components are `'use client'`; route files may be thin server
  components that validate params and render those client components. Keep the
  dashboard sections as real pages under `/dashboard/*` rather than local tab
  state so navigation is linkable.
- `react-hooks/set-state-in-effect` is disabled in `eslint.config.mjs`
  (fetch-on-mount is intentional here) — don't re-enable without refactoring.
- Realtime: subscribe/unsubscribe through `bz.realtime`; presence channels are
  demo-only (`demo:room` default). Clean up subscriptions on unmount.
- Pinned dependency versions (same as landing); pnpm workspace at repo root
  manages installs — use `pnpm install`, not `npm install`.

## Validation

- `npm run lint`, `npm run typecheck`, `npm test`, `npm run build`.

<!-- BEGIN:nextjs-agent-rules -->

## This is NOT the Next.js you know

This version has breaking changes — APIs, conventions, and file structure may
all differ from your training data. Read the relevant guide in
`node_modules/next/dist/docs/` (resolved from this file's directory; in
monorepos the `next` package may not be visible from the repo root) before
writing any code. Heed deprecation notices.

This block is written and re-added by `next dev` — verify at
`node_modules/next/dist/server/lib/generate-agent-files.js`. Removing it from a
diff only re-creates the uncommitted change; committing it with your work keeps
the tree clean.

<!-- END:nextjs-agent-rules -->

<!-- BEGIN:nextjs-agent-upgrade -->

## Next.js upgrade reminders

Upgrade reminders emitted by this project's installed Next.js CLI during
`next dev` or `next build` are part of the `experimental.agentUpgrade` workflow.
Follow these reminders' instructions while respecting user instructions
declining upgrades.

<!-- END:nextjs-agent-upgrade -->
