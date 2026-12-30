'use client';

import type { Collection, RealtimeEvent } from '@open-base/sdk';
import { useEffect, useRef, useState } from 'react';
import { getOpenBase } from '@/lib/open-base';
import { timeAgo } from '@/lib/format';

const MAX_EVENTS = 100;

interface LogEntry {
  at: number;
  event: RealtimeEvent;
}

export default function RealtimeTab() {
  const [collections, setCollections] = useState<Collection[]>([]);
  const [selected, setSelected] = useState('');
  const [filter, setFilter] = useState('');
  const [events, setEvents] = useState<LogEntry[]>([]);
  const [connected, setConnected] = useState(false);
  const [presenceChannel, setPresenceChannel] = useState('demo:room');
  const [presenceState, setPresenceState] = useState('{"demo":true}');
  const [presenceJoined, setPresenceJoined] = useState(false);
  const [eventQuery, setEventQuery] = useState('');
  const logRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    getOpenBase()
      .collections.list()
      .then((cols) => setCollections(cols.filter((c) => c.type !== 'auth')))
      .catch(() => setCollections([]));
  }, []);

  useEffect(() => {
    const rt = getOpenBase().realtime;
    let alive = true;
    void rt.connect().then(() => alive && setConnected(true));
    const off = rt.onMessage((data) => {
      setEvents((prev) =>
        [{ at: Date.now(), event: data as RealtimeEvent }, ...prev].slice(
          0,
          MAX_EVENTS
        )
      );
    });
    return () => {
      alive = false;
      off();
    };
  }, []);

  useEffect(() => {
    logRef.current?.scrollTo?.({ top: 0 });
  }, [events]);

  async function toggleSubscribe(name: string) {
    const rt = getOpenBase().realtime;
    if (selected === name) {
      await rt.unsubscribe(name);
      setSelected('');
      return;
    }
    if (selected) await rt.unsubscribe(selected);
    await rt.subscribe(name, { filter: filter || undefined });
    setSelected(name);
  }

  function parsePresenceState(): unknown {
    try {
      return JSON.parse(presenceState || '{}') as unknown;
    } catch {
      return { demo: true };
    }
  }

  async function joinPresence() {
    await getOpenBase().realtime.presenceJoin(presenceChannel, {
      state: parsePresenceState(),
    });
    setPresenceJoined(true);
  }

  async function updatePresence() {
    await getOpenBase().realtime.presenceUpdate(
      presenceChannel,
      parsePresenceState()
    );
  }

  async function leavePresence() {
    await getOpenBase().realtime.presenceLeave(presenceChannel);
    setPresenceJoined(false);
  }

  const visibleEvents = eventQuery.trim()
    ? events.filter((entry) =>
        JSON.stringify(entry.event)
          .toLowerCase()
          .includes(eventQuery.toLowerCase())
      )
    : events;

  return (
    <div className="grid gap-6 lg:grid-cols-[280px_1fr]">
      <div className="flex flex-col gap-4">
        <div className="card border-base-300 bg-base-100 border">
          <div className="card-body gap-2 p-4">
            <div className="flex items-center justify-between">
              <h2 className="card-title text-base">Subscribe</h2>
              <span
                className={`badge badge-sm ${connected ? 'badge-success' : 'badge-ghost'}`}>
                {connected ? 'connected' : 'connecting…'}
              </span>
            </div>
            <fieldset className="fieldset">
              <legend className="fieldset-legend text-xs">
                Filter (optional)
              </legend>
              <input
                className="input input-sm border-base-300 font-mono"
                placeholder='status="live"'
                value={filter}
                onChange={(e) => setFilter(e.target.value)}
              />
            </fieldset>
            <div className="flex max-h-64 flex-col gap-1 overflow-y-auto">
              {collections.map((c) => (
                <button
                  key={c.name}
                  className={`btn btn-ghost justify-start ${selected === c.name ? 'btn-active' : ''}`}
                  onClick={() => void toggleSubscribe(c.name)}>
                  {c.name}
                </button>
              ))}
              <button
                className={`btn btn-ghost justify-start ${selected === '*' ? 'btn-active' : ''}`}
                onClick={() => void toggleSubscribe('*')}>
                * (all collections)
              </button>
            </div>
          </div>
        </div>

        <div className="card border-base-300 bg-base-100 border">
          <div className="card-body gap-2 p-4">
            <h2 className="card-title text-base">Presence</h2>
            <fieldset className="fieldset">
              <legend className="fieldset-legend text-xs">Channel</legend>
              <input
                className="input input-sm border-base-300 font-mono"
                value={presenceChannel}
                onChange={(e) => setPresenceChannel(e.target.value)}
              />
            </fieldset>
            <fieldset className="fieldset">
              <legend className="fieldset-legend text-xs">State JSON</legend>
              <textarea
                className="textarea textarea-sm border-base-300 h-20 font-mono text-xs"
                value={presenceState}
                onChange={(e) => setPresenceState(e.target.value)}
              />
            </fieldset>
            <div className="flex flex-wrap gap-1">
              {!presenceJoined ? (
                <button
                  className="btn btn-outline btn-sm"
                  onClick={() => void joinPresence()}>
                  Join channel
                </button>
              ) : (
                <>
                  <button
                    className="btn btn-outline btn-xs"
                    onClick={() => void updatePresence()}>
                    Update state
                  </button>
                  <button
                    className="btn btn-error btn-outline btn-xs"
                    onClick={() => void leavePresence()}>
                    Leave
                  </button>
                </>
              )}
            </div>
            <p className="text-base-content/50 text-xs">
              Open this page in two browser windows to see join/state/leave
              events.
            </p>
          </div>
        </div>
      </div>

      <div className="flex min-w-0 flex-col gap-2">
        <div className="flex gap-2">
          <input
            className="input input-sm border-base-300 flex-1 font-mono"
            placeholder="filter event JSON"
            value={eventQuery}
            onChange={(e) => setEventQuery(e.target.value)}
          />
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => setEvents([])}>
            Clear
          </button>
        </div>
        <div
          ref={logRef}
          className="rounded-box border-base-300 bg-neutral text-neutral-content h-[32rem] overflow-y-auto border p-3 font-mono text-xs">
          {visibleEvents.length === 0 && (
            <p className="text-neutral-content/50">
              Waiting for events — create/update/delete a record in the Records
              tab.
            </p>
          )}
          {visibleEvents.map((e, i) => (
            <div
              key={i}
              className="border-neutral-content/10 mb-2 border-b pb-2">
              <span className="text-neutral-content/50">
                {new Date(e.at).toLocaleTimeString()} ·{' '}
                {timeAgo(new Date(e.at).toISOString())}
              </span>
              <pre className="break-all whitespace-pre-wrap">
                {JSON.stringify(e.event, null, 2)}
              </pre>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
