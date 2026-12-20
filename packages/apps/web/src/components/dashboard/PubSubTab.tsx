'use client';

import { useCallback, useEffect, useState } from 'react';
import {
  apiDelete,
  apiGet,
  apiPost,
  encodeSegment,
  errorMessage,
} from '@/lib/api';
import type { PubSubMessage, PubSubTopic } from '@/lib/admin-types';
import { timeAgo } from '@/lib/format';
import { Empty, ErrorAlert, Field, Panel } from './ui';

export default function PubSubTab() {
  const [topics, setTopics] = useState<PubSubTopic[]>([]);
  const [topic, setTopic] = useState('');
  const [newTopic, setNewTopic] = useState('');
  const [body, setBody] = useState('');
  const [messages, setMessages] = useState<PubSubMessage[]>([]);
  const [error, setError] = useState('');

  const loadTopics = useCallback(async () => {
    try {
      const items = await apiGet<PubSubTopic[]>('/api/pubsub/topics');
      setTopics(items);
      setTopic((current) => current || items[0]?.name || '');
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  const loadMessages = useCallback(async () => {
    if (!topic) return;
    try {
      setMessages(
        await apiGet<PubSubMessage[]>(
          `/api/pubsub/topics/${encodeSegment(topic)}/messages`
        )
      );
    } catch (e) {
      setError(errorMessage(e));
    }
  }, [topic]);

  useEffect(() => {
    void loadTopics();
  }, [loadTopics]);
  useEffect(() => {
    void loadMessages();
  }, [loadMessages]);

  async function createTopic() {
    try {
      await apiPost('/api/pubsub/topics', { name: newTopic.trim() });
      setTopic(newTopic.trim());
      setNewTopic('');
      await loadTopics();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function publish() {
    try {
      await apiPost(`/api/pubsub/topics/${encodeSegment(topic)}/messages`, {
        body,
      });
      setBody('');
      await loadMessages();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function removeTopic(name: string) {
    try {
      await apiDelete(`/api/pubsub/topics/${encodeSegment(name)}`);
      if (topic === name) setTopic('');
      setMessages([]);
      await loadTopics();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="grid gap-6 lg:grid-cols-[300px_1fr]">
      <div className="flex flex-col gap-4">
        <Panel title="Topics">
          {topics.map((item) => (
            <div key={item.id} className="flex items-center gap-1">
              <button
                className={`btn btn-ghost flex-1 justify-start font-mono ${topic === item.name ? 'btn-active' : ''}`}
                onClick={() => setTopic(item.name)}>
                {item.name}
              </button>
              <button
                className="btn btn-ghost btn-xs text-error"
                onClick={() => void removeTopic(item.name)}>
                del
              </button>
            </div>
          ))}
          {topics.length === 0 && <Empty>No topics yet.</Empty>}
        </Panel>
        <Panel title="New topic">
          <Field label="Name">
            <input
              className="input input-sm border-base-300 font-mono"
              value={newTopic}
              onChange={(e) => setNewTopic(e.target.value)}
              placeholder="events"
            />
          </Field>
          <button
            className="btn btn-primary btn-sm"
            disabled={!newTopic.trim()}
            onClick={() => void createTopic()}>
            Create
          </button>
        </Panel>
      </div>

      <div className="flex flex-col gap-4">
        <Panel
          title={topic ? `Publish to ${topic}` : 'Publish'}
          actions={
            <button
              className="btn btn-secondary btn-sm"
              disabled={!topic || !body}
              onClick={() => void publish()}>
              Publish
            </button>
          }>
          <textarea
            className="textarea border-base-300 h-24 font-mono text-xs"
            value={body}
            onChange={(e) => setBody(e.target.value)}
            placeholder='{"type":"user.created"}'
          />
          <p className="text-base-content/60 text-xs">
            Subscribers can consume this topic through server-sent events at{' '}
            <code>/api/pubsub/{topic || ':name'}/stream</code>.
          </p>
        </Panel>
        <Panel title="Messages">
          {messages.map((message) => (
            <div
              key={message.id}
              className="border-base-300 mb-2 rounded border p-3">
              <div className="text-base-content/50 mb-1 text-xs">
                {timeAgo(message.created_at)}
              </div>
              <pre className="font-mono text-xs break-all whitespace-pre-wrap">
                {message.body}
              </pre>
            </div>
          ))}
          {messages.length === 0 && (
            <Empty>
              {topic ? 'No messages published.' : 'Select a topic.'}
            </Empty>
          )}
        </Panel>
        <ErrorAlert error={error} />
      </div>
    </div>
  );
}
