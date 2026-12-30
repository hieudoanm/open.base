'use client';

import type { Collection, RecordData } from '@open-base/sdk';
import { Fragment, useCallback, useEffect, useState } from 'react';
import { getOpenBase } from '@/lib/open-base';
import { shortId, timeAgo, tryParseJson } from '@/lib/format';
import { Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

export default function RecordsTab() {
  const [collections, setCollections] = useState<Collection[]>([]);
  const [name, setName] = useState('');
  const [records, setRecords] = useState<RecordData[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(1);
  const [totalPages, setTotalPages] = useState(1);
  const [search, setSearch] = useState('');
  const [filter, setFilter] = useState('');
  const [sort, setSort] = useState('');
  const [expand, setExpand] = useState('');
  const [json, setJson] = useState('{}');
  const [editing, setEditing] = useState<RecordData | null>(null);
  const [expanded, setExpanded] = useState<string | null>(null);
  const [error, setError] = useState('');

  const loadCollections = useCallback(async () => {
    try {
      const cols = await getOpenBase().collections.list();
      setCollections(cols.filter((c) => c.type !== 'auth'));
    } catch {
      setCollections([]);
    }
  }, []);

  const loadRecords = useCallback(async () => {
    if (!name) return;
    setError('');
    try {
      const result = await getOpenBase()
        .collection(name)
        .list({
          page,
          perPage: 20,
          search: search || undefined,
          filter: filter || undefined,
          sort: sort || undefined,
          expand: expand || undefined,
        });
      setRecords(result.records);
      setTotal(result.total);
      setTotalPages(Math.max(1, result.total_pages));
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  }, [name, page, search, filter, sort, expand]);

  useEffect(() => {
    void loadCollections();
  }, [loadCollections]);

  useEffect(() => {
    void loadRecords();
  }, [loadRecords]);

  function chooseCollection(next: string) {
    setName(next);
    setPage(1);
    setEditing(null);
    setExpanded(null);
    setJson('{}');
  }

  async function saveRecord() {
    const data = tryParseJson(json);
    if (!data) {
      setError('Record data must be a JSON object');
      return;
    }
    setError('');
    try {
      if (editing) {
        await getOpenBase().collection(name).replace(editing.id, data);
        setEditing(null);
      } else {
        await getOpenBase().collection(name).create(data);
      }
      setJson('{}');
      await loadRecords();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  }

  function editRecord(record: RecordData) {
    setEditing(record);
    setJson(JSON.stringify(record.data, null, 2));
    setError('');
  }

  async function deleteRecord(id: string) {
    try {
      await getOpenBase().collection(name).delete(id);
      if (editing?.id === id) {
        setEditing(null);
        setJson('{}');
      }
      await loadRecords();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  }

  return (
    <div className="grid gap-6 lg:grid-cols-[280px_1fr]">
      <Panel title="Collections">
        {collections.length === 0 && (
          <p className="text-base-content/60 text-sm">
            None yet — create one in the Collections page.
          </p>
        )}
        {collections.map((c) => (
          <button
            key={c.name}
            className={`btn btn-ghost justify-start ${name === c.name ? 'btn-active' : ''}`}
            onClick={() => chooseCollection(c.name)}>
            {c.name}
          </button>
        ))}
      </Panel>

      <div className="flex flex-col gap-4">
        {name ? (
          <>
            <Panel title={`${name} query`}>
              <div className="grid gap-2 md:grid-cols-2 xl:grid-cols-4">
                <Field label="Search">
                  <input
                    className="input input-sm border-base-300 font-mono"
                    placeholder="full text"
                    value={search}
                    onChange={(e) => {
                      setSearch(e.target.value);
                      setPage(1);
                    }}
                  />
                </Field>
                <Field label="Filter">
                  <input
                    className="input input-sm border-base-300 font-mono"
                    placeholder='status="live"'
                    value={filter}
                    onChange={(e) => {
                      setFilter(e.target.value);
                      setPage(1);
                    }}
                  />
                </Field>
                <Field label="Sort">
                  <input
                    className="input input-sm border-base-300 font-mono"
                    placeholder="-created_at"
                    value={sort}
                    onChange={(e) => {
                      setSort(e.target.value);
                      setPage(1);
                    }}
                  />
                </Field>
                <Field label="Expand relations">
                  <input
                    className="input input-sm border-base-300 font-mono"
                    placeholder="author,comments"
                    value={expand}
                    onChange={(e) => setExpand(e.target.value)}
                  />
                </Field>
              </div>
              <div className="flex flex-wrap items-center gap-2">
                <span className="text-base-content/60 text-sm">
                  {total} record{total === 1 ? '' : 's'}
                </span>
                <button
                  className="btn btn-ghost btn-xs"
                  disabled={page <= 1}
                  onClick={() => setPage((p) => Math.max(1, p - 1))}>
                  ← prev
                </button>
                <span className="text-xs">
                  page {page} / {totalPages}
                </span>
                <button
                  className="btn btn-ghost btn-xs"
                  disabled={page >= totalPages}
                  onClick={() => setPage((p) => p + 1)}>
                  next →
                </button>
                <button
                  className="btn btn-ghost btn-xs"
                  onClick={() => void loadRecords()}>
                  refresh
                </button>
              </div>
            </Panel>

            <Panel
              title={editing ? `Edit ${shortId(editing.id)}` : 'Create record'}
              actions={
                <div className="flex gap-2">
                  {editing && (
                    <button
                      className="btn btn-ghost btn-sm"
                      onClick={() => {
                        setEditing(null);
                        setJson('{}');
                      }}>
                      Cancel
                    </button>
                  )}
                  <button
                    className="btn btn-primary btn-sm"
                    onClick={() => void saveRecord()}>
                    {editing ? 'Update' : 'Create'}
                  </button>
                </div>
              }>
              <textarea
                className="textarea border-base-300 h-28 font-mono text-xs"
                placeholder='{"title": "Hello"}'
                value={json}
                onChange={(e) => setJson(e.target.value)}
              />
              <ErrorAlert error={error} />
            </Panel>

            <div className="rounded-box border-base-300 bg-base-100 overflow-x-auto border">
              <table className="table">
                <thead>
                  <tr>
                    <th>ID</th>
                    <th>Data</th>
                    <th>Created</th>
                    <th>Updated</th>
                    <th />
                  </tr>
                </thead>
                <tbody>
                  {records.map((r) => (
                    <Fragment key={r.id}>
                      <tr className={editing?.id === r.id ? 'bg-base-200' : ''}>
                        <td className="font-mono text-xs">{shortId(r.id)}</td>
                        <td
                          className="max-w-md truncate font-mono text-xs"
                          title={JSON.stringify(r.data)}>
                          {JSON.stringify(r.data)}
                        </td>
                        <td className="text-xs">{timeAgo(r.created_at)}</td>
                        <td className="text-xs">{timeAgo(r.updated_at)}</td>
                        <td className="flex gap-1">
                          <button
                            className="btn btn-ghost btn-xs"
                            onClick={() =>
                              setExpanded(expanded === r.id ? null : r.id)
                            }>
                            {expanded === r.id ? 'hide' : 'inspect'}
                          </button>
                          <button
                            className="btn btn-ghost btn-xs"
                            onClick={() => editRecord(r)}>
                            edit
                          </button>
                          <button
                            className="btn btn-ghost btn-xs text-error"
                            onClick={() => void deleteRecord(r.id)}>
                            delete
                          </button>
                        </td>
                      </tr>
                      {expanded === r.id && (
                        <tr>
                          <td colSpan={5} className="bg-base-200/60">
                            <JsonPreview value={r} />
                          </td>
                        </tr>
                      )}
                    </Fragment>
                  ))}
                </tbody>
              </table>
              {records.length === 0 && <Empty>No records</Empty>}
            </div>
          </>
        ) : (
          <div className="alert">Select a collection on the left.</div>
        )}
      </div>
    </div>
  );
}
