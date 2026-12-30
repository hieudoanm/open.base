'use client';

import type { Flag, FlagEvaluation, FlagRule } from '@open-base/sdk';
import { useCallback, useEffect, useState } from 'react';
import { getOpenBase } from '@/lib/open-base';
import { errorMessage } from '@/lib/api';
import { Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

function parseJson(text: string, fallback: unknown): unknown {
  if (!text.trim()) return fallback;
  return JSON.parse(text) as unknown;
}

export default function FlagsTab() {
  const [flags, setFlags] = useState<Flag[]>([]);
  const [selected, setSelected] = useState('');
  const [name, setName] = useState('new-feature');
  const [enabled, setEnabled] = useState(true);
  const [description, setDescription] = useState('');
  const [payload, setPayload] = useState('{}');
  const [rules, setRules] = useState('[]');
  const [context, setContext] = useState('{"plan":"pro"}');
  const [evaluation, setEvaluation] =
    useState<Record<string, FlagEvaluation>>();
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      setFlags(await getOpenBase().flags.list());
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  function edit(flag: Flag) {
    setSelected(flag.name);
    setName(flag.name);
    setEnabled(flag.enabled);
    setDescription(flag.description || '');
    setPayload(JSON.stringify(flag.payload ?? {}, null, 2));
    setRules(JSON.stringify(flag.rules ?? [], null, 2));
    setError('');
  }

  async function save() {
    setError('');
    try {
      const body = {
        enabled,
        description,
        payload: parseJson(payload, {}),
        rules: parseJson(rules, []) as FlagRule[],
      };
      const saved = selected
        ? await getOpenBase().flags.update(selected, body)
        : await getOpenBase().flags.upsert({ name: name.trim(), ...body });
      setSelected(saved.name);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function evaluate() {
    setError('');
    try {
      const names = name.trim() ? [name.trim()] : [];
      setEvaluation(
        await getOpenBase().flags.evaluate(
          names,
          (parseJson(context, {}) || {}) as Record<string, unknown>
        )
      );
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function remove(flag: Flag) {
    try {
      await getOpenBase().flags.remove(flag.name);
      if (selected === flag.name) setSelected('');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="grid gap-6 lg:grid-cols-[320px_1fr]">
      <Panel title="Feature flags">
        <button
          className="btn btn-outline btn-sm"
          onClick={() => {
            setSelected('');
            setName('new-feature');
            setEnabled(true);
            setDescription('');
            setPayload('{}');
            setRules('[]');
          }}>
          New flag
        </button>
        {flags.map((flag) => (
          <div
            key={flag.name}
            className="border-base-300 flex items-center gap-2 rounded border p-2">
            <button
              className="btn btn-ghost btn-sm flex-1 justify-start font-mono"
              onClick={() => edit(flag)}>
              {flag.name}
            </button>
            <span
              className={`badge badge-xs ${flag.enabled ? 'badge-success' : 'badge-ghost'}`}>
              {flag.enabled ? 'on' : 'off'}
            </span>
            <button
              className="btn btn-ghost btn-xs text-error"
              onClick={() => void remove(flag)}>
              del
            </button>
          </div>
        ))}
        {flags.length === 0 && <Empty>No flags yet.</Empty>}
      </Panel>

      <div className="flex flex-col gap-4">
        <Panel
          title={selected ? `Edit ${selected}` : 'Create flag'}
          actions={
            <button
              className="btn btn-primary btn-sm"
              onClick={() => void save()}>
              Save
            </button>
          }>
          <div className="grid gap-3 md:grid-cols-2">
            <Field label="Name">
              <input
                className="input input-sm border-base-300 font-mono"
                value={name}
                onChange={(e) => setName(e.target.value)}
              />
            </Field>
            <Field label="Description">
              <input
                className="input input-sm border-base-300"
                value={description}
                onChange={(e) => setDescription(e.target.value)}
              />
            </Field>
          </div>
          <label className="flex items-center gap-2 text-sm">
            <input
              type="checkbox"
              className="toggle toggle-sm"
              checked={enabled}
              onChange={(e) => setEnabled(e.target.checked)}
            />
            Enabled
          </label>
          <div className="grid gap-3 xl:grid-cols-2">
            <Field label="Payload JSON">
              <textarea
                className="textarea border-base-300 h-36 font-mono text-xs"
                value={payload}
                onChange={(e) => setPayload(e.target.value)}
              />
            </Field>
            <Field label="Targeting rules JSON">
              <textarea
                className="textarea border-base-300 h-36 font-mono text-xs"
                value={rules}
                onChange={(e) => setRules(e.target.value)}
              />
            </Field>
          </div>
          <p className="text-base-content/60 text-xs">
            Example rule:{' '}
            <code>{'[{"attribute":"plan","op":"eq","value":"pro"}]'}</code>
          </p>
        </Panel>

        <Panel
          title="Evaluate"
          actions={
            <button
              className="btn btn-secondary btn-sm"
              onClick={() => void evaluate()}>
              Evaluate
            </button>
          }>
          <Field label="Context JSON">
            <textarea
              className="textarea border-base-300 h-24 font-mono text-xs"
              value={context}
              onChange={(e) => setContext(e.target.value)}
            />
          </Field>
          {evaluation && <JsonPreview value={evaluation} />}
        </Panel>
        <ErrorAlert error={error} />
      </div>
    </div>
  );
}
