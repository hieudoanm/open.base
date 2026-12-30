import { beforeEach, describe, expect, it, vi } from 'vitest';
import { api, apiGet, queryString } from '../api';

const holder = vi.hoisted(() => ({
  request: vi.fn(),
}));

vi.mock('@/lib/open-base', () => ({
  getOpenBase: () => ({
    http: {
      request: holder.request,
    },
  }),
}));

describe('api helper', () => {
  beforeEach(() => {
    holder.request.mockReset();
    holder.request.mockResolvedValue({ ok: true });
  });

  it('sends authenticated requests through the SDK HTTP facade', async () => {
    await expect(api('PATCH', '/api/settings', { a: 1 })).resolves.toEqual({
      ok: true,
    });
    expect(holder.request).toHaveBeenCalledWith('PATCH', '/api/settings', {
      a: 1,
    });
  });

  it('supports GET convenience calls', async () => {
    await apiGet('/api/health');
    expect(holder.request).toHaveBeenCalledWith(
      'GET',
      '/api/health',
      undefined
    );
  });

  it('serializes query parameters', () => {
    expect(queryString({ page: 2, filter: 'a="b"', empty: '' })).toBe(
      '?page=2&filter=a%3D%22b%22'
    );
  });
});
