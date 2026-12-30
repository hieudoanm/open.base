# 11 — Deployment

- **Docker (recommended):**
  `docker run -d -p 8080:8080 -e JWT_SECRET="$(openssl rand -hex 32)" -v open-base-data:/data ghcr.io/hieudoanm/open.base:latest`
  or `docker build -t open-base .` from source.
- **Binary:** `cargo build --release` → `./target/release/open-base serve`;
  release binaries via GitHub Releases / `install.sh` if present.
- **Env vars:** `PORT`, `OPEN_BASE_DATA`, `JWT_SECRET`, `OPEN_BASE_SECRETS_KEY`.
- **Data:** everything under `$OPEN_BASE_DATA` (`data.db`, `secrets.key`,
  `uploads/`) — back up by copying the directory while stopped.
- **Docs site:** `packages/landing` static export → GitHub Pages at `/open.base`
  (`BASE_PATH=/open.base`).
- **Demo app:** `packages/apps/cross/tauri` dev server on :3001.
