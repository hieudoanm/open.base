'use client';

import type { EdgeFunction, FunctionLog } from '@open-base/sdk';
import { useCallback, useEffect, useState } from 'react';
import { getOpenBase } from '@/lib/open-base';
import { errorMessage } from '@/lib/api';
import { Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

const STARTER = `function handler({ input, auth }) {
  return {
    message: 'hello from OpenBase',
    input,
    user: auth?.email ?? null,
  };
}`;

function parseJson(text: string): unknown {
  if (!text.trim()) return undefined;
  return JSON.parse(text) as unknown;
}

export default function FunctionsTab() {
  const [functions, setFunctions] = useState<EdgeFunction[]>([]);
  const [selected, setSelected] = useState('');
  const [name, setName] = useState('hello');
  const [code, setCode] = useState(STARTER);
  const [input, setInput] = useState('{"name":"OpenBase"}');
  const [result, setResult] = useState<unknown>();
  const [logs, setLogs] = useState<FunctionLog[]>([]);
  const [invocationId, setInvocationId] = useState('');
  const [invocationPolicy, setInvocationPolicy] = useState('authenticated');
  const [timeoutMs, setTimeoutMs] = useState(5000);
  const [fetchHosts, setFetchHosts] = useState('');
  const [allowFetch, setAllowFetch] = useState(false);
  const [allowWrite, setAllowWrite] = useState(false);
  const [allowSecrets, setAllowSecrets] = useState(false);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      const list = await getOpenBase().functions.list();
      setFunctions(list);
      if (selected)
        setLogs(
          await getOpenBase()
            .functions.logs(selected)
            .catch(() => [])
        );
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, [selected]);

  useEffect(() => {
    void load();
  }, [load]);

  function edit(fn: EdgeFunction) {
    setSelected(fn.name);
    setName(fn.name);
    setCode(fn.code);
    setInvocationPolicy(fn.invocation_policy || 'authenticated');
    setTimeoutMs(fn.timeout_ms || 5000);
    setFetchHosts(fn.fetch_hosts || '');
    setAllowFetch(Boolean(fn.allow_fetch));
    setAllowWrite(Boolean(fn.allow_write));
    setAllowSecrets(Boolean(fn.allow_secrets));
    setResult(undefined);
    setError('');
  }

  async function save() {
    setBusy(true);
    setError('');
    try {
      const fn = await getOpenBase().functions.upsertWithOptions(
        name.trim(),
        code,
        {
          invocationPolicy,
          timeoutMs,
          fetchHosts,
          allowFetch,
          allowWrite,
          allowSecrets,
        }
      );
      setSelected(fn.name);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function invoke() {
    setBusy(true);
    setError('');
    try {
      setResult(
        await getOpenBase().functions.invoke(name.trim(), parseJson(input))
      );
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function invokeAsync() {
    setBusy(true);
    setError('');
    try {
      const id = await getOpenBase().functions.invokeAsync(
        name.trim(),
        parseJson(input)
      );
      setInvocationId(id);
      setResult({ invocation: id, status: 'running' });
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }

  async function pollInvocation() {
    if (!invocationId) return;
    try {
      const log = await getOpenBase().functions.invocation(invocationId);
      setResult(log);
      if (name.trim()) setLogs(await getOpenBase().functions.logs(name.trim()));
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function remove() {
    if (!selected) return;
    setError('');
    try {
      await getOpenBase().functions.remove(selected);
      setSelected('');
      setName('hello');
      setCode(STARTER);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="grid gap-6 lg:grid-cols-[280px_1fr]">
      <Panel title="Functions">
        <button
          className="btn btn-outline btn-sm"
          onClick={() => {
            setSelected('');
            setName('hello');
            setCode(STARTER);
          }}>
          New function
        </button>
        <div className="flex max-h-96 flex-col gap-1 overflow-y-auto">
          {functions.map((fn) => (
            <button
              key={fn.name}
              className={`btn btn-ghost justify-start font-mono ${selected === fn.name ? 'btn-active' : ''}`}
              onClick={() => edit(fn)}>
              {fn.name}
            </button>
          ))}
        </div>
        {functions.length === 0 && <Empty>No edge functions yet.</Empty>}
      </Panel>

      <div className="flex flex-col gap-4">
        <Panel
          title={selected ? `Edit ${selected}` : 'Create function'}
          actions={
            <div className="flex gap-2">
              {selected && (
                <button
                  className="btn btn-error btn-outline btn-sm"
                  onClick={() => void remove()}>
                  Delete
                </button>
              )}
              <button
                className="btn btn-primary btn-sm"
                disabled={busy || !name.trim()}
                onClick={() => void save()}>
                Save
              </button>
            </div>
          }>
          <Field label="Name">
            <input
              className="input input-sm border-base-300 font-mono"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="hello"
            />
          </Field>
          <Field label="JavaScript source">
            <textarea
              className="textarea border-base-300 h-80 font-mono text-xs"
              spellCheck={false}
              value={code}
              onChange={(e) => setCode(e.target.value)}
            />
          </Field>
          <div className="grid gap-3 md:grid-cols-2">
            <Field label="Invocation policy">
              <select
                className="select select-sm border-base-300"
                value={invocationPolicy}
                onChange={(e) => setInvocationPolicy(e.target.value)}>
                {['public', 'authenticated', 'admin'].map((policy) => (
                  <option key={policy}>{policy}</option>
                ))}
              </select>
            </Field>
            <Field label="Timeout (ms)">
              <input
                className="input input-sm border-base-300"
                type="number"
                min={1}
                value={timeoutMs}
                onChange={(e) => setTimeoutMs(Number(e.target.value) || 5000)}
              />
            </Field>
            <Field label="Fetch host allowlist">
              <input
                className="input input-sm border-base-300 font-mono"
                placeholder="api.example.com,*.trusted.dev or *"
                value={fetchHosts}
                onChange={(e) => setFetchHosts(e.target.value)}
              />
            </Field>
            <div className="flex items-end gap-3 pb-1 text-xs">
              {(
                [
                  ['fetch', allowFetch, setAllowFetch],
                  ['write', allowWrite, setAllowWrite],
                  ['secrets', allowSecrets, setAllowSecrets],
                ] as const
              ).map(([label, value, setter]) => (
                <label key={label} className="flex items-center gap-1">
                  <input
                    className="checkbox checkbox-xs"
                    type="checkbox"
                    checked={value}
                    onChange={(e) => setter(e.target.checked)}
                  />
                  {label}
                </label>
              ))}
            </div>
          </div>
          <p className="text-base-content/60 text-xs">
            Export behavior is PocketBase/Supabase-like: define{' '}
            <code>handler(event)</code> or <code>main(event)</code>. The event
            contains <code>input</code> and optional <code>auth</code>. Enabled
            capabilities expose <code>openbase.records</code>,{' '}
            <code>openbase.cache</code>, <code>openbase.secrets</code>,{' '}
            <code>openbase.storage</code> and a host-allowlisted{' '}
            <code>fetch()</code>.
          </p>
        </Panel>

        <Panel
          title="Invoke"
          actions={
            <div className="flex gap-2">
              {invocationId && (
                <button
                  className="btn btn-outline btn-sm"
                  onClick={() => void pollInvocation()}>
                  Poll async
                </button>
              )}
              <button
                className="btn btn-outline btn-sm"
                disabled={busy || !name.trim()}
                onClick={() => void invokeAsync()}>
                Run async
              </button>
              <button
                className="btn btn-secondary btn-sm"
                disabled={busy || !name.trim()}
                onClick={() => void invoke()}>
                Run
              </button>
            </div>
          }>
          <Field label="Input JSON">
            <textarea
              className="textarea border-base-300 h-24 font-mono text-xs"
              value={input}
              onChange={(e) => setInput(e.target.value)}
            />
          </Field>
          {result !== undefined && <JsonPreview value={result} />}
        </Panel>

        <Panel title={`Execution logs (${logs.length})`}>
          <div className="flex max-h-56 flex-col gap-2 overflow-y-auto">
            {logs.map((log) => (
              <div
                key={log.id}
                className="border-base-300 rounded border p-2 text-xs">
                <div className="mb-1 flex gap-2">
                  <span
                    className={`badge badge-xs ${log.status === 'success' ? 'badge-success' : log.status === 'error' ? 'badge-error' : 'badge-info'}`}>
                    {log.status}
                  </span>
                  <span className="font-mono">{log.duration_ms ?? 0}ms</span>
                  <span className="text-base-content/50 truncate">
                    {log.created_at}
                  </span>
                </div>
                {log.error ? (
                  <code className="text-error break-all">{log.error}</code>
                ) : (
                  <code className="break-all">{log.result || '(running)'}</code>
                )}
              </div>
            ))}
            {logs.length === 0 && <Empty>No invocations logged yet.</Empty>}
          </div>
        </Panel>
        <ErrorAlert error={error} />
      </div>
    </div>
  );
}
