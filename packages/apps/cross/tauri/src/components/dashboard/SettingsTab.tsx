'use client';

import type { ApiKey, CreatedApiKey, MigrationRecord } from '@open-base/sdk';
import { useCallback, useEffect, useState } from 'react';
import {
  apiDelete,
  apiGet,
  apiPost,
  apiPut,
  encodeSegment,
  errorMessage,
} from '@/lib/api';
import type { TransferSummary } from '@/lib/admin-types';
import { getOpenBase } from '@/lib/open-base';
import { CopyButton, Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

const DBML_EXAMPLE = `Table users {
  id integer [pk]
  email varchar [unique]
  created_at timestamp
}

Table posts {
  id integer [pk]
  user_id integer [ref: > users.id]
  title varchar
}`;

export default function SettingsTab() {
  const [settings, setSettings] = useState<Record<string, unknown>>({});
  const [key, setKey] = useState('');
  const [value, setValue] = useState('');
  const [exportData, setExportData] = useState<unknown>();
  const [importJson, setImportJson] = useState('');
  const [summary, setSummary] = useState<TransferSummary | null>(null);
  const [backupPath, setBackupPath] = useState('');
  const [dbml, setDbml] = useState(DBML_EXAMPLE);
  const [diagram, setDiagram] = useState<unknown>();
  const [apiKeys, setApiKeys] = useState<ApiKey[]>([]);
  const [apiKeyName, setApiKeyName] = useState('automation');
  const [apiKeyScopes, setApiKeyScopes] = useState(
    'records:read,records:write'
  );
  const [createdApiKey, setCreatedApiKey] = useState<CreatedApiKey | null>(
    null
  );
  const [migrations, setMigrations] = useState<MigrationRecord[]>([]);
  const [migrationJson, setMigrationJson] = useState('');
  const [migrationResult, setMigrationResult] = useState<unknown>();
  const [typescript, setTypescript] = useState('');
  const [error, setError] = useState('');

  const load = useCallback(async () => {
    try {
      setSettings(await apiGet<Record<string, unknown>>('/api/settings'));
      setApiKeys(
        await getOpenBase()
          .apiKeys.list()
          .catch(() => [])
      );
      setMigrations(
        await getOpenBase()
          .admin.migrations()
          .catch(() => [])
      );
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  async function saveSetting() {
    try {
      await apiPut('/api/settings', { [key]: value });
      setKey('');
      setValue('');
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function deleteSetting(name: string) {
    try {
      await apiDelete(`/api/settings/${encodeSegment(name)}`);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function runBackup() {
    try {
      const res = await apiPost<{ path: string }>('/api/backup/run', {});
      setBackupPath(res.path);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function exportAll() {
    try {
      const data = await apiGet('/api/export');
      setExportData(data);
      const blob = new Blob([JSON.stringify(data, null, 2)], {
        type: 'application/json',
      });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `open-base-export-${new Date().toISOString().slice(0, 10)}.json`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function importAll(skipExisting: boolean) {
    try {
      const parsed = JSON.parse(importJson) as unknown;
      const res = await apiPost<TransferSummary>(
        `/api/import?skip_existing=${skipExisting}`,
        parsed
      );
      setSummary(res);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function createApiKey() {
    try {
      const scopes = apiKeyScopes
        .split(',')
        .map((scope) => scope.trim())
        .filter(Boolean);
      const created = await getOpenBase().apiKeys.create({
        name: apiKeyName,
        scopes,
      });
      setCreatedApiKey(created);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function revokeApiKey(id: string) {
    try {
      await getOpenBase().apiKeys.revoke(id);
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function exportMigration() {
    try {
      const migration = await getOpenBase().admin.exportMigration();
      const text = JSON.stringify(migration, null, 2);
      setMigrationJson(text);
      const blob = new Blob([text], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `open-base-migration-${new Date().toISOString().slice(0, 10)}.json`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function applyMigration() {
    try {
      setMigrationResult(
        await getOpenBase().admin.applyMigration(JSON.parse(migrationJson))
      );
      await load();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function generateTypescript() {
    try {
      const generated = await getOpenBase().admin.typescriptTypes();
      setTypescript(generated.typescript);
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function convertDbml() {
    try {
      setDiagram(
        await apiPost('/api/dbml/convert', {
          dbml,
          formats: ['sql', 'mermaid'],
        })
      );
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  return (
    <div className="flex flex-col gap-6">
      <div className="grid gap-6 xl:grid-cols-2">
        <Panel title="Server settings">
          <div className="grid gap-2 md:grid-cols-[220px_1fr_auto]">
            <input
              className="input input-sm border-base-300 font-mono"
              placeholder="key"
              value={key}
              onChange={(e) => setKey(e.target.value)}
            />
            <input
              className="input input-sm border-base-300 font-mono"
              placeholder="value"
              value={value}
              onChange={(e) => setValue(e.target.value)}
            />
            <button
              className="btn btn-primary btn-sm"
              disabled={!key}
              onClick={() => void saveSetting()}>
              Set
            </button>
          </div>
          <div className="overflow-x-auto">
            <table className="table">
              <thead>
                <tr>
                  <th>Key</th>
                  <th>Value</th>
                  <th />
                </tr>
              </thead>
              <tbody>
                {Object.entries(settings).map(([name, val]) => (
                  <tr key={name}>
                    <td className="font-mono text-xs">{name}</td>
                    <td className="max-w-md truncate font-mono text-xs">
                      {String(val)}
                    </td>
                    <td className="flex gap-1">
                      <button
                        className="btn btn-ghost btn-xs"
                        onClick={() => {
                          setKey(name);
                          setValue(String(val));
                        }}>
                        edit
                      </button>
                      <button
                        className="btn btn-ghost btn-xs text-error"
                        onClick={() => void deleteSetting(name)}>
                        del
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
            {Object.keys(settings).length === 0 && (
              <Empty>No settings configured.</Empty>
            )}
          </div>
          <p className="text-base-content/60 text-xs">
            Useful keys include <code>app_url</code>, <code>smtp_host</code>,{' '}
            <code>smtp_port</code>, <code>smtp_user</code>,{' '}
            <code>smtp_pass</code>, <code>backup_schedule</code>,{' '}
            <code>backup_dir</code>, <code>backup_keep</code>,{' '}
            <code>webauthn_rp_id</code>, <code>webauthn_rp_origin</code>, and
            OAuth/OIDC provider settings. Generic OIDC uses{' '}
            <code>oidc_&lt;name&gt;_issuer</code>,{' '}
            <code>oidc_&lt;name&gt;_client_id</code> and{' '}
            <code>oidc_&lt;name&gt;_client_secret</code>.
          </p>
        </Panel>

        <Panel
          title="Backups"
          actions={
            <button
              className="btn btn-primary btn-sm"
              onClick={() => void runBackup()}>
              Run backup
            </button>
          }>
          <p className="text-base-content/70 text-sm">
            SQLite snapshots use <code>VACUUM INTO</code>. Configure automatic
            backups with the <code>backup_schedule</code> cron setting.
          </p>
          {backupPath && (
            <div className="alert alert-success py-2 text-sm">
              Snapshot written to <code>{backupPath}</code>
            </div>
          )}
          <div className="mockup-code text-xs">
            <pre data-prefix="$">
              <code>
                {
                  'curl -H "Authorization: Bearer $TOKEN" http://localhost:8090/api/backup -o backup.db'
                }
              </code>
            </pre>
          </div>
        </Panel>
      </div>

      <div className="grid gap-6 xl:grid-cols-2">
        <Panel
          title="Export / import"
          actions={
            <button
              className="btn btn-secondary btn-sm"
              onClick={() => void exportAll()}>
              Export JSON
            </button>
          }>
          <Field label="Import payload JSON">
            <textarea
              className="textarea border-base-300 h-48 font-mono text-xs"
              value={importJson}
              onChange={(e) => setImportJson(e.target.value)}
              placeholder='{"collections":[],"records":{},"buckets":[],"files":[]}'
            />
          </Field>
          <div className="flex gap-2">
            <button
              className="btn btn-primary btn-sm"
              disabled={!importJson.trim()}
              onClick={() => void importAll(false)}>
              Import
            </button>
            <button
              className="btn btn-outline btn-sm"
              disabled={!importJson.trim()}
              onClick={() => void importAll(true)}>
              Import, skip existing
            </button>
          </div>
          {summary && <JsonPreview value={summary} />}
          {exportData !== undefined && (
            <details className="mt-2">
              <summary className="cursor-pointer text-sm">
                Last export preview
              </summary>
              <JsonPreview value={exportData} />
            </details>
          )}
        </Panel>

        <Panel
          title="DBML schema studio"
          actions={
            <button
              className="btn btn-secondary btn-sm"
              onClick={() => void convertDbml()}>
              Convert
            </button>
          }>
          <textarea
            className="textarea border-base-300 h-48 font-mono text-xs"
            value={dbml}
            onChange={(e) => setDbml(e.target.value)}
            spellCheck={false}
          />
          {diagram !== undefined && <JsonPreview value={diagram} />}
        </Panel>
      </div>

      <div className="grid gap-6 xl:grid-cols-3">
        <Panel
          title="Scoped API keys"
          actions={
            <button
              className="btn btn-primary btn-sm"
              disabled={!apiKeyName.trim()}
              onClick={() => void createApiKey()}>
              Create
            </button>
          }>
          <Field label="Name">
            <input
              className="input input-sm border-base-300"
              value={apiKeyName}
              onChange={(e) => setApiKeyName(e.target.value)}
            />
          </Field>
          <Field label="Scopes">
            <input
              className="input input-sm border-base-300 font-mono"
              value={apiKeyScopes}
              onChange={(e) => setApiKeyScopes(e.target.value)}
              placeholder="records:read,files:read"
            />
          </Field>
          {createdApiKey && (
            <div className="alert alert-success flex items-center justify-between gap-2 py-2 text-xs">
              <code className="truncate">{createdApiKey.plaintext}</code>
              <CopyButton text={createdApiKey.plaintext} label="copy once" />
            </div>
          )}
          <div className="flex max-h-44 flex-col gap-2 overflow-y-auto">
            {apiKeys.map((apiKey) => (
              <div
                key={apiKey.id}
                className="border-base-300 flex items-center gap-2 rounded border p-2 text-xs">
                <span className="flex-1 truncate">{apiKey.name}</span>
                <code>{apiKey.prefix}</code>
                <span className="badge badge-xs badge-outline">
                  {apiKey.scopes.length || 'full'}
                </span>
                <button
                  className="btn btn-ghost btn-xs text-error"
                  onClick={() => void revokeApiKey(apiKey.id)}>
                  revoke
                </button>
              </div>
            ))}
            {apiKeys.length === 0 && <Empty>No machine keys.</Empty>}
          </div>
        </Panel>

        <Panel
          title="Schema migrations"
          actions={
            <button
              className="btn btn-secondary btn-sm"
              onClick={() => void exportMigration()}>
              Export
            </button>
          }>
          <Field label="Migration JSON">
            <textarea
              className="textarea border-base-300 h-36 font-mono text-xs"
              value={migrationJson}
              onChange={(e) => setMigrationJson(e.target.value)}
            />
          </Field>
          <div className="flex gap-2">
            <button
              className="btn btn-primary btn-sm"
              disabled={!migrationJson.trim()}
              onClick={() => void applyMigration()}>
              Apply / seed
            </button>
          </div>
          {migrationResult !== undefined && (
            <JsonPreview value={migrationResult} />
          )}
          <p className="text-base-content/60 text-xs">
            Applied: {migrations.length}. Existing seed IDs are skipped, so
            migration application is repeatable.
          </p>
        </Panel>

        <Panel
          title="TypeScript typegen"
          actions={
            <div className="flex gap-2">
              {typescript && (
                <CopyButton text={typescript} label="copy types" />
              )}
              <button
                className="btn btn-secondary btn-sm"
                onClick={() => void generateTypescript()}>
                Generate
              </button>
            </div>
          }>
          {typescript ? (
            <pre className="bg-base-200 max-h-72 overflow-auto rounded p-3 font-mono text-xs">
              {typescript}
            </pre>
          ) : (
            <Empty>Generate interfaces from collection schemas.</Empty>
          )}
        </Panel>
      </div>
      <ErrorAlert error={error} />
    </div>
  );
}
