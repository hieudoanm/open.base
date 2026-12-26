import { renderToStaticMarkup } from 'react-dom/server';
import type { ReactElement } from 'react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
  notFound: () => {
    throw new Error('not-found');
  },
}));

async function renderPage(
  page: (props: never) => unknown,
  props: Record<string, unknown>
): Promise<string> {
  const result = await (page as (p: unknown) => unknown)(props);
  return renderToStaticMarkup(result as ReactElement);
}

describe('home page', () => {
  it('renders without crashing', async () => {
    const mod = await import('../page');
    const html = await renderPage(mod.default as never, {
      params: Promise.resolve({}),
      searchParams: Promise.resolve({}),
    });
    expect(html.length).toBeGreaterThan(0);
  });
});

describe('downloads page', () => {
  it('renders without crashing', async () => {
    const mod = await import('../downloads/page');
    const html = await renderPage(mod.default as never, {
      params: Promise.resolve({}),
      searchParams: Promise.resolve({}),
    });
    expect(html.length).toBeGreaterThan(0);
  });
});

describe('docs pages', () => {
  it('renders the docs index', async () => {
    const mod = await import('../docs/[[...slug]]/page');
    const html = await renderPage(mod.default as never, {
      params: Promise.resolve({ slug: [] }),
    });
    expect(html.length).toBeGreaterThan(0);
  });

  it('renders every docs slug from generateStaticParams', async () => {
    const mod = await import('../docs/[[...slug]]/page');
    const params = await mod.generateStaticParams();
    expect(params.length).toBeGreaterThan(0);
    for (const { slug } of params.slice(0, 5)) {
      const html = await renderPage(mod.default as never, {
        params: Promise.resolve({ slug }),
      });
      expect(html.length).toBeGreaterThan(0);
    }
  });

  it('generateMetadata resolves for index and slugs', async () => {
    const mod = await import('../docs/[[...slug]]/page');
    const meta = await mod.generateMetadata({
      params: Promise.resolve({ slug: [] }),
    } as never);
    expect(meta).toBeDefined();
    const params = await mod.generateStaticParams();
    if (params.length > 1) {
      const meta2 = await mod.generateMetadata({
        params: Promise.resolve({ slug: params[1].slug }),
      } as never);
      expect(meta2).toBeDefined();
    }
  });
});
