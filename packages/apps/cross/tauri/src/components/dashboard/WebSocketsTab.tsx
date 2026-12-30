'use client';

import { useCallback, useEffect, useState } from 'react';
import {
  apiDelete,
  apiGet,
  apiPost,
  encodeSegment,
  errorMessage,
} from '@/lib/api';
import type { WSConnection, WSMessage } from '@/lib/admin-types';
import { shortId, timeAgo } from '@/lib/format';
import { Empty, ErrorAlert, Field, Panel } from './ui';

export default function WebSocketsTab() {
  const [connections, setConnections] = useState<WSConnection[]>([]);
  const [messages, setMessages] = useState<WSMessage[]>([]);
  const [broadcast, setBroadcast] = useState(
    '{"type":"announcement","message":"hello"}'
  );
  const [directId, setDirectId] = useState('');
  const [direct, setDirect] = useState('{"type":"ping"}');
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      const [conns, msgs] = await Promise.all([
        apiGet<WSConnection[]>('/api/websockets'),
        apiGet<WSMessage[]>('/api/websockets/messages'),
      ]);
      setConnections(conns);
      setMessages(msgs);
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

  async function sendBroadcast() {
    try {
      await apiPost('/api/websockets/broadcast', { content: broadcast });
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function sendDirect() {
    try {
      await apiPost(`/api/websockets/${encodeSegment(directId)}/send`, {
        content: direct,
      });
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function closeConnection(conn: WSConnection) {
    try {
      await apiDelete(`/api/websockets/${encodeSegment(conn.id)}`);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="grid gap-6 xl:grid-cols-[420px_1fr]">
      <div className="flex flex-col gap-4">
        <Panel
          title="Broadcast"
          actions={
            <button
              className="btn btn-primary btn-sm"
              onClick={() => void sendBroadcast()}>
              Send
            </button>
          }>
          <Field label="Frame JSON/text">
            <textarea
              className="textarea border-base-300 h-24 font-mono text-xs"
              value={broadcast}
              onChange={(e) => setBroadcast(e.target.value)}
            />
          </Field>
        </Panel>
        <Panel
          title="Direct message"
          actions={
            <button
              className="btn btn-secondary btn-sm"
              disabled={!directId}
              onClick={() => void sendDirect()}>
              Send
            </button>
          }>
          <Field label="Connection">
            <select
              className="select select-sm border-base-300 font-mono"
              value={directId}
              onChange={(e) => setDirectId(e.target.value)}>
              <option value="">Choose…</option>
              {connections
                .filter((c) => c.is_active)
                .map((c) => (
                  <option key={c.id} value={c.id}>
                    {shortId(c.id)} · {c.remote_addr}
                  </option>
                ))}
            </select>
          </Field>
          <Field label="Frame JSON/text">
            <textarea
              className="textarea border-base-300 h-20 font-mono text-xs"
              value={direct}
              onChange={(e) => setDirect(e.target.value)}
            />
          </Field>
        </Panel>
        <Panel
          title="Connections"
          actions={
            <button
              className="btn btn-ghost btn-xs"
              onClick={() => void load()}>
              refresh
            </button>
          }>
          {connections.map((conn) => (
            <div
              key={conn.id}
              className="border-base-300 rounded border p-2 text-xs">
              <div className="flex items-center gap-2">
                <code>{shortId(conn.id)}</code>
                <span
                  className={`badge badge-xs ${conn.is_active ? 'badge-success' : 'badge-ghost'}`}>
                  {conn.is_active ? 'active' : 'closed'}
                </span>
                <span className="flex-1">{conn.remote_addr}</span>
                {conn.is_active && (
                  <button
                    className="btn btn-ghost btn-xs text-error"
                    onClick={() => void closeConnection(conn)}>
                    close
                  </button>
                )}
              </div>
              <div className="text-base-content/60 mt-1 truncate">
                {conn.user_agent || conn.path}
              </div>
            </div>
          ))}
          {connections.length === 0 && <Empty>No WebSocket connections.</Empty>}
        </Panel>
      </div>

      <Panel title="Message audit">
        {messages.map((message) => (
          <div
            key={message.id}
            className="border-base-300 mb-2 rounded border p-3">
            <div className="mb-1 flex gap-2 text-xs">
              <span
                className={`badge badge-xs ${message.direction === 'sent' ? 'badge-info' : 'badge-success'}`}>
                {message.direction}
              </span>
              <code>{shortId(message.connection_id)}</code>
              <span className="text-base-content/50">
                {timeAgo(message.created_at)}
              </span>
            </div>
            <pre className="font-mono text-xs break-all whitespace-pre-wrap">
              {message.content}
            </pre>
          </div>
        ))}
        {messages.length === 0 && <Empty>No messages recorded.</Empty>}
        <ErrorAlert error={error} />
      </Panel>
    </div>
  );
}
