'use client';

import { useCallback, useEffect, useState } from 'react';
import {
  apiDelete,
  apiGet,
  apiPost,
  encodeSegment,
  errorMessage,
} from '@/lib/api';
import type { CacheEntry } from '@/lib/admin-types';
import { timeAgo } from '@/lib/format';
import { Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

export default function CacheTab() {
  const [entries, setEntries] = useState<CacheEntry[]>([]);
  const [stats, setStats] = useState<unknown>();
  const [key, setKey] = useState('');
  const [value, setValue] = useState('');
  const [ttl, setTtl] = useState('');
  const [opKey, setOpKey] = useState('');
  const [opValue, setOpValue] = useState('');
  const [result, setResult] = useState<unknown>();
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      const [items, nextStats] = await Promise.all([
        apiGet<CacheEntry[]>('/api/cache'),
        apiGet('/api/cache/stats'),
      ]);
      setEntries(items);
      setStats(nextStats);
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  async function setEntry() {
    setError('');
    try {
      await apiPost('/api/cache', {
        key,
        value,
        ttl: ttl ? Number(ttl) : undefined,
      });
      setKey('');
      setValue('');
      setTtl('');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function remove(item: CacheEntry) {
    try {
      await apiDelete(`/api/cache/${encodeSegment(item.key)}`);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function operation(
    op:
      | 'inspect'
      | 'incr'
      | 'append'
      | 'expire'
      | 'exists'
      | 'ttl'
      | 'list'
      | 'hash'
  ) {
    if (!opKey.trim()) return;
    setError('');
    const k = encodeSegment(opKey.trim());
    try {
      let out: unknown;
      if (op === 'inspect') out = await apiGet(`/api/cache/${k}`);
      if (op === 'incr')
        out = await apiPost(`/api/cache/${k}/incr`, {
          by: Number(opValue || 1),
        });
      if (op === 'append')
        out = await apiPost(`/api/cache/${k}/append`, { value: opValue });
      if (op === 'expire')
        out = await apiPost(`/api/cache/${k}/expire`, {
          ttl: Number(opValue || 60),
        });
      if (op === 'exists') out = await apiGet(`/api/cache/exists/${k}`);
      if (op === 'ttl') out = await apiGet(`/api/cache/${k}/ttl`);
      if (op === 'list') out = await apiGet(`/api/cache/${k}/list`);
      if (op === 'hash') out = await apiGet(`/api/cache/${k}/hash`);
      setResult(out);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function flush() {
    if (!window.confirm('Flush every cache key?')) return;
    try {
      await apiDelete('/api/cache');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="grid gap-6 xl:grid-cols-[380px_1fr]">
      <div className="flex flex-col gap-4">
        <Panel title="Set key">
          <Field label="Key">
            <input
              className="input input-sm border-base-300 font-mono"
              value={key}
              onChange={(e) => setKey(e.target.value)}
              placeholder="session:123"
            />
          </Field>
          <Field label="Value">
            <textarea
              className="textarea border-base-300 h-20 font-mono text-xs"
              value={value}
              onChange={(e) => setValue(e.target.value)}
            />
          </Field>
          <Field label="TTL seconds (optional)">
            <input
              className="input input-sm border-base-300"
              type="number"
              value={ttl}
              onChange={(e) => setTtl(e.target.value)}
            />
          </Field>
          <button
            className="btn btn-primary btn-sm"
            disabled={!key || !value}
            onClick={() => void setEntry()}>
            Set
          </button>
        </Panel>

        <Panel title="Redis-style operations">
          <Field label="Key">
            <input
              className="input input-sm border-base-300 font-mono"
              value={opKey}
              onChange={(e) => setOpKey(e.target.value)}
            />
          </Field>
          <Field label="Operation value">
            <input
              className="input input-sm border-base-300 font-mono"
              value={opValue}
              onChange={(e) => setOpValue(e.target.value)}
              placeholder="increment, suffix, or TTL"
            />
          </Field>
          <div className="flex flex-wrap gap-1">
            {(
              [
                'inspect',
                'incr',
                'append',
                'expire',
                'exists',
                'ttl',
                'list',
                'hash',
              ] as const
            ).map((op) => (
              <button
                key={op}
                className="btn btn-outline btn-xs"
                onClick={() => void operation(op)}>
                {op}
              </button>
            ))}
          </div>
          {result !== undefined && <JsonPreview value={result} />}
        </Panel>

        <Panel
          title="Stats"
          actions={
            <button
              className="btn btn-error btn-outline btn-xs"
              onClick={() => void flush()}>
              Flush all
            </button>
          }>
          <JsonPreview value={stats ?? {}} />
        </Panel>
      </div>

      <Panel title="Keys">
        <div className="overflow-x-auto">
          <table className="table">
            <thead>
              <tr>
                <th>Key</th>
                <th>Value</th>
                <th>TTL</th>
                <th>Updated</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {entries.map((entry) => (
                <tr key={entry.key}>
                  <td className="font-mono text-xs">{entry.key}</td>
                  <td className="max-w-sm truncate font-mono text-xs">
                    {entry.value}
                  </td>
                  <td className="text-xs">
                    {entry.ttl > 0 ? `${entry.ttl}s` : '∞'}
                  </td>
                  <td className="text-xs">{timeAgo(entry.updated_at)}</td>
                  <td>
                    <button
                      className="btn btn-ghost btn-xs text-error"
                      onClick={() => void remove(entry)}>
                      del
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {entries.length === 0 && <Empty>No cache entries.</Empty>}
        </div>
        <ErrorAlert error={error} />
      </Panel>
    </div>
  );
}
