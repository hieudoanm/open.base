'use client';

import { useCallback, useEffect, useState } from 'react';
import { api, apiGet, errorMessage } from '@/lib/api';
import type { ApiMethod } from '@/lib/api';
import type { UsersPage } from '@/lib/admin-types';
import { getOpenBase } from '@/lib/open-base';
import { ErrorAlert, Field, JsonPreview, Panel } from './ui';

interface Counts {
  users?: number;
  collections?: number;
  buckets?: number;
  functions?: number;
  flags?: number;
  webhooks?: number;
  cronjobs?: number;
}

export default function OverviewTab() {
  const [health, setHealth] = useState<unknown>();
  const [counts, setCounts] = useState<Counts>({});
  const [method, setMethod] = useState<ApiMethod>('GET');
  const [path, setPath] = useState('/api/health');
  const [body, setBody] = useState('{}');
  const [response, setResponse] = useState<unknown>();
  const [batchText, setBatchText] = useState(
    JSON.stringify(
      [
        { method: 'GET', url: '/api/collections' },
        { method: 'GET', url: '/api/cache/stats' },
      ],
      null,
      2
    )
  );
  const [batchResult, setBatchResult] = useState<unknown>();
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    const bz = getOpenBase();
    const results = await Promise.allSettled([
      bz.health(),
      apiGet<UsersPage>('/api/auth/users?per_page=1'),
      bz.collections.list(),
      bz.files.listBuckets(),
      bz.functions.list(),
      bz.flags.list(),
      apiGet<unknown[]>('/api/webhooks'),
      apiGet<unknown[]>('/api/cronjobs'),
    ]);
    if (results[0].status === 'fulfilled') setHealth(results[0].value);
    const count = (index: number) => {
      const r = results[index];
      if (r.status !== 'fulfilled') return undefined;
      const v = r.value as unknown;
      if (Array.isArray(v)) return v.length;
      if (v && typeof v === 'object' && 'total' in v)
        return Number((v as { total: number }).total);
      return undefined;
    };
    setCounts({
      users: count(1),
      collections: count(2),
      buckets: count(3),
      functions: count(4),
      flags: count(5),
      webhooks: count(6),
      cronjobs: count(7),
    });
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  async function send() {
    setError('');
    try {
      const payload =
        method === 'GET' || method === 'DELETE' || !body.trim()
          ? undefined
          : JSON.parse(body);
      setResponse(await api(method, path, payload));
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function sendBatch() {
    setError('');
    try {
      const requests = JSON.parse(batchText) as unknown;
      setBatchResult(await api('POST', '/api/batch', { requests }));
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  const cards = [
    ['Users', counts.users],
    ['Collections', counts.collections],
    ['Buckets', counts.buckets],
    ['Functions', counts.functions],
    ['Flags', counts.flags],
    ['Webhooks', counts.webhooks],
    ['Cron jobs', counts.cronjobs],
  ] as const;

  return (
    <div className="flex flex-col gap-6">
      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-7">
        {cards.map(([label, value]) => (
          <div
            key={label}
            className="stat border-base-300 bg-base-100 rounded-box border p-4">
            <div className="stat-title text-xs">{label}</div>
            <div className="stat-value text-2xl">{value ?? '—'}</div>
          </div>
        ))}
      </div>

      <div className="grid gap-6 xl:grid-cols-2">
        <Panel
          title="Server health"
          actions={
            <button
              className="btn btn-ghost btn-xs"
              onClick={() => void load()}>
              refresh
            </button>
          }>
          <JsonPreview value={health ?? { status: 'unavailable' }} />
          <div className="flex flex-wrap gap-2">
            <a
              className="btn btn-outline btn-sm"
              href={`${getOpenBase().http.baseUrl}/api/docs`}
              target="_blank"
              rel="noreferrer">
              OpenAPI docs ↗
            </a>
            <a
              className="btn btn-outline btn-sm"
              href={`${getOpenBase().http.baseUrl}/api/openapi.json`}
              target="_blank"
              rel="noreferrer">
              openapi.json ↗
            </a>
          </div>
        </Panel>

        <Panel title="Feature coverage">
          <div className="flex flex-wrap gap-2">
            {[
              'auth + MFA/OAuth/OTP',
              'dynamic collections',
              'record rules',
              'filter/sort/expand',
              'file storage',
              'realtime websockets',
              'presence',
              'edge functions',
              'feature flags',
              'webhooks',
              'cron jobs',
              'cache',
              'pub/sub',
              'notifications',
              'logs',
              'secrets',
              'RBAC',
              'settings',
              'backup/import/export',
              'DBML',
              'batch API',
              'OpenAPI',
            ].map((feature) => (
              <span key={feature} className="badge badge-outline badge-sm">
                {feature}
              </span>
            ))}
          </div>
        </Panel>
      </div>

      <Panel
        title="API explorer"
        actions={
          <button
            className="btn btn-primary btn-sm"
            onClick={() => void send()}>
            Send
          </button>
        }>
        <div className="grid gap-2 md:grid-cols-[120px_1fr]">
          <select
            className="select select-sm border-base-300"
            value={method}
            onChange={(e) => setMethod(e.target.value as ApiMethod)}>
            {(['GET', 'POST', 'PATCH', 'PUT', 'DELETE'] as const).map((m) => (
              <option key={m}>{m}</option>
            ))}
          </select>
          <input
            className="input input-sm border-base-300 font-mono"
            value={path}
            onChange={(e) => setPath(e.target.value)}
            placeholder="/api/collections"
          />
        </div>
        <Field label="JSON body">
          <textarea
            className="textarea border-base-300 h-28 font-mono text-xs"
            value={body}
            onChange={(e) => setBody(e.target.value)}
          />
        </Field>
        <ErrorAlert error={error} />
        {response !== undefined && <JsonPreview value={response} />}
        <p className="text-base-content/60 text-xs">
          Every request uses the SDK singleton and its current bearer token. Try{' '}
          <code>/api/settings</code>, <code>/api/cache/stats</code>, or build
          batch workflows with <code>/api/batch</code>.
        </p>
      </Panel>

      <Panel
        title="Batch requests"
        actions={
          <button
            className="btn btn-secondary btn-sm"
            onClick={() => void sendBatch()}>
            Run batch
          </button>
        }>
        <Field label="Sub-request array JSON">
          <textarea
            className="textarea border-base-300 h-40 font-mono text-xs"
            value={batchText}
            onChange={(e) => setBatchText(e.target.value)}
          />
        </Field>
        {batchResult !== undefined && <JsonPreview value={batchResult} />}
        <p className="text-base-content/60 text-xs">
          Execute up to 50 authenticated API calls in one round trip. Each item
          accepts <code>method</code>, <code>url</code> and optional{' '}
          <code>body</code>; the caller&apos;s bearer token is forwarded to each
          sub-request.
        </p>
      </Panel>
    </div>
  );
}
