/**
 * E2E screenshot capture — renders the production bundle (out/) in
 * headless Chromium and saves PNGs into ../screenshots/.
 *
 * Usage: pnpm e2e:screenshots   (run `pnpm build` first if out/ is stale)
 */

import { createServer } from 'node:http';
import { mkdir, readFile, stat } from 'node:fs/promises';
import { extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from 'playwright';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const DIST_DIR = join(ROOT, 'out');
const SHOTS_DIR = join(ROOT, 'screenshots');

const MIME = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.txt': 'text/plain; charset=utf-8',
};

async function resolveFile(urlPath) {
  let file = normalize(join(DIST_DIR, decodeURIComponent(urlPath)));
  if (file !== DIST_DIR && !file.startsWith(`${DIST_DIR}${sep}`)) return null;
  const fileStat = await stat(file).catch(() => null);
  if (fileStat?.isDirectory()) file = join(file, 'index.html');
  if ((await stat(file).catch(() => null))?.isFile()) return file;
  // SPA fallback: client-side routers render deep paths from the root shell
  const fallback = join(DIST_DIR, 'index.html');
  return (await stat(fallback).catch(() => null))?.isFile() ? fallback : null;
}

function serve() {
  return new Promise((resolve) => {
    const server = createServer(async (req, res) => {
      const file = await resolveFile(
        new URL(req.url ?? '/', 'http://localhost').pathname
      );
      if (!file) {
        res.writeHead(404).end('not found');
        return;
      }
      res.writeHead(200, {
        'content-type': MIME[extname(file)] ?? 'application/octet-stream',
        'cache-control': 'no-store',
      });
      res.end(await readFile(file));
    });
    server.listen(0, '127.0.0.1', () => resolve(server));
  });
}

if (!(await stat(DIST_DIR).catch(() => null))?.isDirectory()) {
  throw new Error(
    `production bundle not found at ${DIST_DIR}; run pnpm build first`
  );
}

await mkdir(SHOTS_DIR, { recursive: true });
const server = await serve();
const base = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch();

try {
  const context = await browser.newContext({
    viewport: { width: 1280, height: 800 },
    deviceScaleFactor: 2,
  });
  const page = await context.newPage();
  const shots = [
    ['home', '/', 1500],
    ['login', '/login/', 1200],
    ['reset-password', '/reset-password/', 1000],
    ['verify-email', '/verify-email/', 1000],
  ];

  for (const [index, [name, path, waitMs]] of shots.entries()) {
    const file = `${String(index).padStart(2, '0')}-${name}.png`;
    const response = await page.goto(`${base}${path}`, {
      waitUntil: 'domcontentloaded',
    });
    if (response && !response.ok()) {
      throw new Error(`${path} → HTTP ${response.status()}`);
    }
    await page.waitForTimeout((waitMs ?? 1000) + 1500);
    await page.screenshot({ path: join(SHOTS_DIR, file) });
    console.log(`saved screenshots/${file}`);
  }
  await context.close();
} finally {
  await browser.close();
  server.close();
}
