'use client';

import { OpenBase } from '@open-base/sdk';

const TOKEN_KEY = 'open_base_demo_token';
const REFRESH_TOKEN_KEY = 'open_base_demo_refresh_token';

let client: OpenBase | undefined;

/** Shared SDK client — token persisted in localStorage across reloads. */
export function getOpenBase(): OpenBase {
  if (!client) {
    client = new OpenBase({
      url: process.env.NEXT_PUBLIC_OPEN_BASE_URL ?? 'http://localhost:8090',
    });
    const token =
      typeof window !== 'undefined' ? localStorage.getItem(TOKEN_KEY) : null;
    if (token) client.http.setToken(token);
    const refreshToken =
      typeof window !== 'undefined'
        ? localStorage.getItem(REFRESH_TOKEN_KEY)
        : null;
    if (refreshToken) client.http.setRefreshToken(refreshToken);
  }
  return client;
}

export function saveSession(token: string, refreshToken?: string): void {
  localStorage.setItem(TOKEN_KEY, token);
  getOpenBase().http.setToken(token);
  if (refreshToken) {
    localStorage.setItem(REFRESH_TOKEN_KEY, refreshToken);
    getOpenBase().http.setRefreshToken(refreshToken);
  }
}

export function clearSession(): void {
  localStorage.removeItem(TOKEN_KEY);
  localStorage.removeItem(REFRESH_TOKEN_KEY);
  getOpenBase().http.setToken(undefined);
  getOpenBase().http.setRefreshToken(undefined);
}

export function isAuthed(): boolean {
  return !!getOpenBase().http.authToken;
}
