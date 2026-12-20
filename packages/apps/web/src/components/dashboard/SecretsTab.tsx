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
import type { Secret } from '@/lib/admin-types';
import { timeAgo } from '@/lib/format';
import { CopyButton, Empty, ErrorAlert, Field, Panel } from './ui';

export default function SecretsTab() {
  const [secrets, setSecrets] = useState<Secret[]>([]);
  const [selected, setSelected] = useState<Secret | null>(null);
  const [name, setName] = useState('');
  const [scope, setScope] = useState('general');
  const [value, setValue] = useState('');
  const [revealed, setRevealed] = useState('');
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      setSecrets(await apiGet<Secret[]>('/api/secrets'));
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  function edit(secret: Secret) {
    setSelected(secret);
    setName(secret.name);
    setScope(secret.scope || 'general');
    setValue('');
    setRevealed('');
  }

  async function save() {
    setError('');
    try {
      if (selected) {
        await apiPatch(`/api/secrets/${encodeSegment(selected.id)}`, {
          name,
          scope,
          ...(value ? { value } : {}),
        });
      } else {
        await apiPost('/api/secrets', { name, scope, value });
      }
      setSelected(null);
      setName('');
      setScope('general');
      setValue('');
      setRevealed('');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function reveal(secret: Secret) {
    setError('');
    try {
      const full = await apiGet<Secret>(
        `/api/secrets/${encodeSegment(secret.id)}`
      );
      edit(secret);
      setRevealed(full.value || '');
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function remove(secret: Secret) {
    try {
      await apiDelete(`/api/secrets/${encodeSegment(secret.id)}`);
      if (selected?.id === secret.id) setSelected(null);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="grid gap-6 lg:grid-cols-[360px_1fr]">
      <Panel title={selected ? `Update ${selected.name}` : 'Create secret'}>
        <Field label="Name">
          <input
            className="input input-sm border-base-300 font-mono"
            value={name}
            onChange={(e) => setName(e.target.value)}
            placeholder="STRIPE_SECRET_KEY"
          />
        </Field>
        <Field label="Scope">
          <input
            className="input input-sm border-base-300 font-mono"
            value={scope}
            onChange={(e) => setScope(e.target.value)}
            placeholder="general"
          />
        </Field>
        <Field label={selected ? 'New value (blank keeps existing)' : 'Value'}>
          <textarea
            className="textarea border-base-300 h-24 font-mono text-xs"
            value={value}
            onChange={(e) => setValue(e.target.value)}
          />
        </Field>
        <div className="flex gap-2">
          <button
            className="btn btn-primary btn-sm"
            disabled={!name.trim() || (!selected && !value)}
            onClick={() => void save()}>
            Save secret
          </button>
          {selected && (
            <button
              className="btn btn-ghost btn-sm"
              onClick={() => setSelected(null)}>
              Cancel
            </button>
          )}
        </div>
        <p className="text-base-content/60 text-xs">
          Values are encrypted at rest with the server-side secrets key and are
          never included in list responses.
        </p>
      </Panel>

      <Panel title="Vault">
        <div className="overflow-x-auto">
          <table className="table">
            <thead>
              <tr>
                <th>Name</th>
                <th>Scope</th>
                <th>Updated</th>
                <th />
              </tr>
            </thead>
            <tbody>
              {secrets.map((secret) => (
                <tr key={secret.id}>
                  <td className="font-mono text-sm">{secret.name}</td>
                  <td>
                    <span className="badge badge-sm badge-outline">
                      {secret.scope}
                    </span>
                  </td>
                  <td className="text-xs">{timeAgo(secret.updated_at)}</td>
                  <td className="flex gap-1">
                    <button
                      className="btn btn-ghost btn-xs"
                      onClick={() => edit(secret)}>
                      edit
                    </button>
                    <button
                      className="btn btn-ghost btn-xs"
                      onClick={() => void reveal(secret)}>
                      reveal
                    </button>
                    <button
                      className="btn btn-ghost btn-xs text-error"
                      onClick={() => void remove(secret)}>
                      del
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {secrets.length === 0 && <Empty>No secrets stored.</Empty>}
        </div>
        {revealed && (
          <div className="alert alert-warning flex items-center justify-between gap-3 py-2 text-sm">
            <code className="break-all">{revealed}</code>
            <CopyButton text={revealed} />
          </div>
        )}
        <ErrorAlert error={error} />
      </Panel>
    </div>
  );
}
