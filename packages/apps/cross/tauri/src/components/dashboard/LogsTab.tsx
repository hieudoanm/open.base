'use client';

import { useCallback, useEffect, useMemo, useState } from 'react';
import { apiDelete, apiGet, apiPost, errorMessage } from '@/lib/api';
import type { LogEntry } from '@/lib/admin-types';
import { timeAgo, tryParseJson } from '@/lib/format';
import { Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

const badge: Record<string, string> = {
  debug: 'badge-ghost',
  info: 'badge-info',
  warn: 'badge-warning',
  error: 'badge-error',
};

export default function LogsTab() {
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [level, setLevel] = useState('info');
  const [message, setMessage] = useState('');
  const [meta, setMeta] = useState('{}');
  const [filter, setFilter] = useState('');
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      setLogs(await apiGet<LogEntry[]>('/api/logs'));
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  useEffect(() => {
    void load();
    const id = window.setInterval(() => void load(), 5000);
    return () => window.clearInterval(id);
  }, [load]);

  const visible = useMemo(() => {
    const q = filter.trim().toLowerCase();
    if (!q) return logs;
    return logs.filter((log) =>
      `${log.level} ${log.message} ${log.meta}`.toLowerCase().includes(q)
    );
  }, [logs, filter]);

  async function create() {
    try {
      JSON.parse(meta || '{}');
      await apiPost('/api/logs', { level, message, meta });
      setMessage('');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function clear() {
    if (!window.confirm('Clear all logs?')) return;
    try {
      await apiDelete('/api/logs');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="grid gap-6 xl:grid-cols-[360px_1fr]">
      <Panel title="Write log">
        <Field label="Level">
          <select
            className="select select-sm border-base-300"
            value={level}
            onChange={(e) => setLevel(e.target.value)}>
            {['debug', 'info', 'warn', 'error'].map((l) => (
              <option key={l}>{l}</option>
            ))}
          </select>
        </Field>
        <Field label="Message">
          <textarea
            className="textarea border-base-300 h-24"
            value={message}
            onChange={(e) => setMessage(e.target.value)}
          />
        </Field>
        <Field label="Metadata JSON">
          <textarea
            className="textarea border-base-300 h-24 font-mono text-xs"
            value={meta}
            onChange={(e) => setMeta(e.target.value)}
          />
        </Field>
        <button
          className="btn btn-primary btn-sm"
          disabled={!message.trim()}
          onClick={() => void create()}>
          Append
        </button>
        <p className="text-base-content/60 text-xs">
          Live consumers can subscribe to <code>/api/logs/stream</code>; this
          view polls every five seconds.
        </p>
      </Panel>

      <Panel
        title="Logs"
        actions={
          <div className="flex gap-2">
            <input
              className="input input-xs border-base-300 w-48"
              placeholder="filter"
              value={filter}
              onChange={(e) => setFilter(e.target.value)}
            />
            <button
              className="btn btn-ghost btn-xs"
              onClick={() => void load()}>
              refresh
            </button>
            <button
              className="btn btn-error btn-outline btn-xs"
              onClick={() => void clear()}>
              clear
            </button>
          </div>
        }>
        {visible.map((log) => (
          <details
            key={log.id}
            className="collapse-arrow border-base-300 bg-base-100 collapse border">
            <summary className="collapse-title text-sm">
              <span
                className={`badge badge-xs mr-2 ${badge[log.level] || 'badge-ghost'}`}>
                {log.level}
              </span>
              {log.message}{' '}
              <span className="text-base-content/50 text-xs">
                · {timeAgo(log.created_at)}
              </span>
            </summary>
            <div className="collapse-content">
              <JsonPreview value={tryParseJson(log.meta) ?? log.meta} />
            </div>
          </details>
        ))}
        {visible.length === 0 && <Empty>No matching logs.</Empty>}
        <ErrorAlert error={error} />
      </Panel>
    </div>
  );
}
