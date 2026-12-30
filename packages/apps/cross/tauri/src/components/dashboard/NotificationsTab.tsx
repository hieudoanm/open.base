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
import type { Notification } from '@/lib/admin-types';
import { timeAgo } from '@/lib/format';
import { Empty, ErrorAlert, Field, Panel } from './ui';

const badge: Record<string, string> = {
  info: 'badge-info',
  success: 'badge-success',
  warning: 'badge-warning',
  error: 'badge-error',
};

export default function NotificationsTab() {
  const [items, setItems] = useState<Notification[]>([]);
  const [title, setTitle] = useState('');
  const [body, setBody] = useState('');
  const [type, setType] = useState('info');
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      setItems(await apiGet<Notification[]>('/api/notifications'));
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

  async function create() {
    try {
      await apiPost('/api/notifications', { title, body, type });
      setTitle('');
      setBody('');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function markRead(item: Notification) {
    try {
      await apiPatch(`/api/notifications/${encodeSegment(item.id)}`, {});
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function remove(item: Notification) {
    try {
      await apiDelete(`/api/notifications/${encodeSegment(item.id)}`);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function clear() {
    if (!window.confirm('Clear all notifications?')) return;
    try {
      await apiDelete('/api/notifications');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  const unread = items.filter((item) => !item.is_read).length;

  return (
    <div className="grid gap-6 lg:grid-cols-[360px_1fr]">
      <Panel title="Create notification">
        <Field label="Title">
          <input
            className="input input-sm border-base-300"
            value={title}
            onChange={(e) => setTitle(e.target.value)}
          />
        </Field>
        <Field label="Body">
          <textarea
            className="textarea border-base-300 h-28"
            value={body}
            onChange={(e) => setBody(e.target.value)}
          />
        </Field>
        <Field label="Type">
          <select
            className="select select-sm border-base-300"
            value={type}
            onChange={(e) => setType(e.target.value)}>
            {['info', 'success', 'warning', 'error'].map((t) => (
              <option key={t}>{t}</option>
            ))}
          </select>
        </Field>
        <button
          className="btn btn-primary btn-sm"
          disabled={!title.trim()}
          onClick={() => void create()}>
          Publish
        </button>
        <p className="text-base-content/60 text-xs">
          Real-time delivery is available through{' '}
          <code>/api/notifications/stream</code>.
        </p>
      </Panel>

      <Panel
        title={`Notifications (${unread} unread)`}
        actions={
          <button
            className="btn btn-error btn-outline btn-xs"
            onClick={() => void clear()}>
            clear all
          </button>
        }>
        {items.map((item) => (
          <div
            key={item.id}
            className={`border-base-300 rounded border p-3 ${item.is_read ? 'opacity-65' : ''}`}>
            <div className="flex flex-wrap items-center gap-2">
              <span
                className={`badge badge-xs ${badge[item.type] || 'badge-info'}`}>
                {item.type}
              </span>
              <strong>{item.title}</strong>
              <span className="text-base-content/50 flex-1 text-xs">
                {timeAgo(item.created_at)}
              </span>
              {!item.is_read && (
                <button
                  className="btn btn-ghost btn-xs"
                  onClick={() => void markRead(item)}>
                  mark read
                </button>
              )}
              <button
                className="btn btn-ghost btn-xs text-error"
                onClick={() => void remove(item)}>
                del
              </button>
            </div>
            {item.body && (
              <p className="text-base-content/70 mt-2 text-sm whitespace-pre-wrap">
                {item.body}
              </p>
            )}
          </div>
        ))}
        {items.length === 0 && <Empty>No notifications.</Empty>}
        <ErrorAlert error={error} />
      </Panel>
    </div>
  );
}
