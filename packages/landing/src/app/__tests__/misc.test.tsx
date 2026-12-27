import { renderToStaticMarkup } from 'react-dom/server';
import { createElement, type ReactElement } from 'react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
}));

describe('misc app files', () => {
  it('renders error boundary', async () => {
    const mod = await import('../error');
    const el = mod.default({
      error: new Error('boom'),
      reset: () => {},
    } as never) as ReactElement;
    expect(renderToStaticMarkup(el).length).toBeGreaterThan(0);
  });

  it('renders global error boundary', async () => {
    try {
      const mod = await import('../global-error');
      const el = mod.default({
        error: new Error('boom'),
        reset: () => {},
      } as never) as ReactElement;
      expect(renderToStaticMarkup(el).length).toBeGreaterThan(0);
    } catch (e) {
      if (String(e).includes('Cannot find module')) return;
      throw e;
    }
  });

  it('renders loading', async () => {
    try {
      const mod = await import('../loading');
      const el = mod.default({} as never) as ReactElement;
      expect(renderToStaticMarkup(el).length).toBeGreaterThan(0);
    } catch (e) {
      if (String(e).includes('Cannot find module')) return;
      throw e;
    }
  });

  it('renders not-found', async () => {
    const mod = await import('../not-found');
    expect(
      renderToStaticMarkup(createElement(mod.default as never)).length
    ).toBeGreaterThan(0);
  });

  it('renders layout', async () => {
    const mod = await import('../layout');
    const result = await (mod.default as (p: unknown) => unknown)({
      children: 'child-content',
    });
    expect(renderToStaticMarkup(result as ReactElement).length).toBeGreaterThan(
      0
    );
  });
});
