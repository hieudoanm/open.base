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
import type { CronJob, CronJobLog } from '@/lib/admin-types';
import { timeAgo } from '@/lib/format';
import { Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

export default function CronTab() {
  const [jobs, setJobs] = useState<CronJob[]>([]);
  const [logs, setLogs] = useState<CronJobLog[]>([]);
  const [selected, setSelected] = useState<CronJob | null>(null);
  const [name, setName] = useState('');
  const [schedule, setSchedule] = useState('0 0 * * * *');
  const [command, setCommand] = useState('');
  const [method, setMethod] = useState('GET');
  const [headers, setHeaders] = useState('[]');
  const [body, setBody] = useState('');
  const [active, setActive] = useState(true);
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      setJobs(await apiGet<CronJob[]>('/api/cronjobs'));
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  const loadLogs = useCallback(async (id: string) => {
    try {
      setLogs(
        await apiGet<CronJobLog[]>(`/api/cronjobs/${encodeSegment(id)}/logs`)
      );
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  function edit(job: CronJob) {
    setSelected(job);
    setName(job.name);
    setSchedule(job.schedule);
    setCommand(job.command);
    setMethod(job.method || 'GET');
    setHeaders(job.headers || '{}');
    setBody(job.body);
    setActive(job.is_active);
    void loadLogs(job.id);
  }

  function reset() {
    setSelected(null);
    setName('');
    setSchedule('0 0 * * * *');
    setCommand('');
    setMethod('GET');
    setHeaders('[]');
    setBody('');
    setActive(true);
    setLogs([]);
  }

  async function save() {
    setError('');
    const payload = { name, schedule, command, method, headers, body };
    try {
      const saved = selected
        ? await apiPatch<CronJob>(
            `/api/cronjobs/${encodeSegment(selected.id)}`,
            { ...payload, is_active: active }
          )
        : await apiPost<CronJob>('/api/cronjobs', payload);
      edit(saved);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function run(job: CronJob) {
    setError('');
    try {
      await apiPost(`/api/cronjobs/${encodeSegment(job.id)}/run`, {});
      await load();
      await loadLogs(job.id);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function remove(job: CronJob) {
    try {
      await apiDelete(`/api/cronjobs/${encodeSegment(job.id)}`);
      if (selected?.id === job.id) reset();
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="grid gap-6 xl:grid-cols-[400px_1fr]">
      <div className="flex flex-col gap-4">
        <Panel
          title={selected ? 'Edit job' : 'Create job'}
          actions={
            selected && (
              <button className="btn btn-ghost btn-sm" onClick={reset}>
                New
              </button>
            )
          }>
          <div className="grid gap-3 md:grid-cols-2">
            <Field label="Name">
              <input
                className="input input-sm border-base-300"
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="nightly-sync"
              />
            </Field>
            <Field label="Cron schedule (sec min hour day month weekday)">
              <input
                className="input input-sm border-base-300 font-mono"
                value={schedule}
                onChange={(e) => setSchedule(e.target.value)}
                placeholder="0 0 * * * *"
              />
            </Field>
          </div>
          <Field label="Command / URL">
            <input
              className="input input-sm border-base-300 font-mono"
              value={command}
              onChange={(e) => setCommand(e.target.value)}
              placeholder="https://example.com/task"
            />
          </Field>
          <div className="grid gap-3 md:grid-cols-[140px_1fr]">
            <Field label="Method">
              <select
                className="select select-sm border-base-300"
                value={method}
                onChange={(e) => setMethod(e.target.value)}>
                {['GET', 'POST', 'PUT', 'PATCH', 'DELETE'].map((m) => (
                  <option key={m}>{m}</option>
                ))}
              </select>
            </Field>
            <Field label="Headers JSON pairs">
              <input
                className="input input-sm border-base-300 font-mono"
                value={headers}
                onChange={(e) => setHeaders(e.target.value)}
              />
            </Field>
          </div>
          <Field label="Body">
            <textarea
              className="textarea border-base-300 h-20 font-mono text-xs"
              value={body}
              onChange={(e) => setBody(e.target.value)}
            />
          </Field>
          <p className="text-base-content/60 text-xs">
            Headers use JSON pairs, for example{' '}
            <code>[[&quot;Authorization&quot;,&quot;Bearer token&quot;]]</code>.
            The scheduler expects the six-field cron format used by the Rust{' '}
            <code>cron</code> crate.
          </p>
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
            disabled={!name || !schedule || !command}
            onClick={() => void save()}>
            Save job
          </button>
        </Panel>

        <Panel title="Jobs">
          {jobs.map((job) => (
            <div key={job.id} className="border-base-300 rounded border p-2">
              <button
                className="btn btn-ghost btn-sm w-full justify-start"
                onClick={() => edit(job)}>
                {job.name}
              </button>
              <div className="flex flex-wrap items-center gap-2 px-2 pb-1 text-xs">
                <code>{job.schedule}</code>
                <span
                  className={`badge badge-xs ${job.is_active ? 'badge-success' : 'badge-ghost'}`}>
                  {job.is_active ? 'active' : 'paused'}
                </span>
                <span className="text-base-content/60 flex-1">
                  {job.last_run_status || 'never run'}
                </span>
                <button
                  className="btn btn-ghost btn-xs"
                  onClick={() => void run(job)}>
                  run
                </button>
                <button
                  className="btn btn-ghost btn-xs text-error"
                  onClick={() => void remove(job)}>
                  del
                </button>
              </div>
            </div>
          ))}
          {jobs.length === 0 && <Empty>No scheduled jobs.</Empty>}
        </Panel>
      </div>

      <Panel title="Execution logs">
        {!selected && <Empty>Select a job to inspect executions.</Empty>}
        {selected && logs.length === 0 && <Empty>No executions yet.</Empty>}
        {logs.map((log) => (
          <details
            key={log.id}
            className="collapse-arrow border-base-300 bg-base-100 collapse border">
            <summary className="collapse-title text-sm">
              <span
                className={`badge badge-xs mr-2 ${log.status === 'success' ? 'badge-success' : 'badge-error'}`}>
                {log.status}
              </span>
              {timeAgo(log.started_at)} · {log.duration_ms}ms
            </summary>
            <div className="collapse-content">
              <JsonPreview value={{ output: log.output, error: log.error }} />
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
