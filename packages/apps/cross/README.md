# packages/apps/cross — cross-platform client

`tauri/` — the Studio control-plane SPA (Next.js) with its Tauri desktop shell.
The Tauri shell (`src-tauri/`) is a thin webview wrapper: all product behaviour
lives in the frontend; the shell adds no product logic of its own. The same
frontend build serves both the browser (Docker/nginx or server-embedded) and the
desktop app.

## Commands

```bash
cd tauri
pnpm install && pnpm dev
pnpm typecheck && pnpm lint && pnpm test && pnpm build
pnpm tauri:dev      # desktop shell, dev
pnpm tauri:build    # desktop shell, production bundle
```
