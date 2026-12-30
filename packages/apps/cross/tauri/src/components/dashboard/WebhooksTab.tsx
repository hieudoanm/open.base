'use client';

import { useCallback, useEffect, useState } from 'react';
import {
  apiDelete,
  apiGet,
  apiPatch,
  apiPost,
  encodeSegment,
  errorMessage,
} from '@/lib/api';
import type { Webhook, WebhookLog } from '@/lib/admin-types';
import { timeAgo } from '@/lib/format';
import { Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

const EVENTS = 'record.create,record.update,record.delete';

export default function WebhooksTab() {
  const [webhooks, setWebhooks] = useState<Webhook[]>([]);
  const [logs, setLogs] = useState<WebhookLog[]>([]);
  const [selected, setSelected] = useState<Webhook | null>(null);
  const [name, setName] = useState('');
  const [url, setUrl] = useState('');
  const [events, setEvents] = useState(EVENTS);
  const [secret, setSecret] = useState('');
  const [active, setActive] = useState(true);
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      setWebhooks(await apiGet<Webhook[]>('/api/webhooks'));
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  const loadLogs = useCallback(async (id: string) => {
    try {
      setLogs(
        await apiGet<WebhookLog[]>(`/api/webhooks/${encodeSegment(id)}/logs`)
      );
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  function edit(hook: Webhook) {
    setSelected(hook);
    setName(hook.name);
    setUrl(hook.url);
    setEvents(hook.events.join(','));
    setSecret(hook.secret);
    setActive(hook.is_active);
    void loadLogs(hook.id);
  }

  function reset() {
    setSelected(null);
    setName('');
    setUrl('');
    setEvents(EVENTS);
    setSecret('');
    setActive(true);
    setLogs([]);
  }

  async function save() {
    setError('');
    const body = {
      name: name.trim(),
      url: url.trim(),
      events: events
        .split(',')
        .map((e) => e.trim())
        .filter(Boolean),
      secret,
    };
    try {
      const saved = selected
        ? await apiPatch<Webhook>(
            `/api/webhooks/${encodeSegment(selected.id)}`,
            { ...body, is_active: active }
          )
        : await apiPost<Webhook>('/api/webhooks', body);
      edit(saved);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function remove(hook: Webhook) {
    try {
      await apiDelete(`/api/webhooks/${encodeSegment(hook.id)}`);
      if (selected?.id === hook.id) reset();
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="grid gap-6 xl:grid-cols-[360px_1fr]">
      <div className="flex flex-col gap-4">
        <Panel
          title={selected ? 'Edit webhook' : 'Create webhook'}
          actions={
            selected && (
              <button className="btn btn-ghost btn-sm" onClick={reset}>
                New
              </button>
            )
          }>
          <Field label="Name">
            <input
              className="input input-sm border-base-300"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="backend-sync"
            />
          </Field>
          <Field label="Target URL">
            <input
              className="input input-sm border-base-300 font-mono"
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              placeholder="https://example.com/hooks/openbase"
            />
          </Field>
          <Field label="Events (comma-separated)">
            <input
              className="input input-sm border-base-300 font-mono"
              value={events}
              onChange={(e) => setEvents(e.target.value)}
            />
          </Field>
          <Field label="Signing secret">
            <input
              className="input input-sm border-base-300 font-mono"
              type="password"
              value={secret}
              onChange={(e) => setSecret(e.target.value)}
            />
          </Field>
          {selected && (
            <label className="flex items-center gap-2 text-sm">
              <input
                type="checkbox"
                className="checkbox checkbox-sm"
                checked={active}
                onChange={(e) => setActive(e.target.checked)}
              />
              Active
            </label>
          )}
          <button
            className="btn btn-primary btn-sm"
            disabled={!name.trim() || !url.trim()}
            onClick={() => void save()}>
            Save webhook
          </button>
        </Panel>

        <Panel title="Configured webhooks">
          {webhooks.map((hook) => (
            <div key={hook.id} className="border-base-300 rounded border p-2">
              <button
                className="btn btn-ghost btn-sm w-full justify-start"
                onClick={() => edit(hook)}>
                {hook.name}
              </button>
              <div className="flex items-center gap-2 px-2 pb-1 text-xs">
                <span
                  className={`badge badge-xs ${hook.is_active ? 'badge-success' : 'badge-ghost'}`}>
                  {hook.is_active ? 'active' : 'off'}
                </span>
                <span className="text-base-content/60 flex-1 truncate font-mono">
                  {hook.url}
                </span>
                <button
                  className="btn btn-ghost btn-xs text-error"
                  onClick={() => void remove(hook)}>
                  del
                </button>
              </div>
            </div>
          ))}
          {webhooks.length === 0 && <Empty>No webhooks yet.</Empty>}
        </Panel>
      </div>

      <Panel title="Delivery logs">
        {!selected && <Empty>Select a webhook to inspect deliveries.</Empty>}
        {selected && logs.length === 0 && (
          <Empty>No deliveries recorded yet.</Empty>
        )}
        {logs.map((log) => (
          <details
            key={log.id}
            className="collapse-arrow border-base-300 bg-base-100 collapse border">
            <summary className="collapse-title text-sm">
              <span
                className={`badge badge-xs mr-2 ${log.status === 'success' ? 'badge-success' : 'badge-error'}`}>
                {log.status}
              </span>
              {log.event} · HTTP {log.response_status || '—'} ·{' '}
              {timeAgo(log.created_at)}
            </summary>
            <div className="collapse-content">
              {log.error && (
                <div className="text-error mb-2 text-xs">{log.error}</div>
              )}
              <JsonPreview
                value={{
                  request: log.request_body,
                  response: log.response_body,
                }}
              />
            </div>
          </details>
        ))}
      </Panel>
      <div className="xl:col-span-2">
        <ErrorAlert error={error} />
      </div>
    </div>
  );
}
