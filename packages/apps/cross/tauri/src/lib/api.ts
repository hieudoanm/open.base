import { getOpenBase } from '@/lib/open-base';

export type ApiMethod = 'GET' | 'POST' | 'PATCH' | 'PUT' | 'DELETE';

/** Authenticated access to OpenBase administration endpoints through the SDK. */
export async function api<T = unknown>(
  method: ApiMethod,
  path: string,
  body?: unknown
): Promise<T> {
  return (await getOpenBase().http.request(method, path, body)) as T;
}

export function apiGet<T = unknown>(path: string): Promise<T> {
  return api<T>('GET', path);
}

export function apiPost<T = unknown>(path: string, body?: unknown): Promise<T> {
  return api<T>('POST', path, body);
}

export function apiPatch<T = unknown>(
  path: string,
  body?: unknown
): Promise<T> {
  return api<T>('PATCH', path, body);
}

export function apiPut<T = unknown>(path: string, body?: unknown): Promise<T> {
  return api<T>('PUT', path, body);
}

export function apiDelete<T = unknown>(path: string): Promise<T> {
  return api<T>('DELETE', path);
}

export function encodeSegment(value: string): string {
  return encodeURIComponent(value);
}

export function queryString(
  params: Record<string, string | number | boolean | undefined>
): string {
  const q = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== '') q.set(key, String(value));
  }
  const out = q.toString();
  return out ? `?${out}` : '';
}

export function errorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;
  return String(error);
}
