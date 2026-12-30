'use client';

import type { Bucket, FileRecord } from '@open-base/sdk';
import { useCallback, useEffect, useRef, useState } from 'react';
import { getOpenBase } from '@/lib/open-base';
import { errorMessage } from '@/lib/api';
import { timeAgo } from '@/lib/format';
import { CopyButton, Empty, ErrorAlert, Field, JsonPreview, Panel } from './ui';

export default function FilesTab() {
  const [buckets, setBuckets] = useState<Bucket[]>([]);
  const [bucket, setBucket] = useState('');
  const [files, setFiles] = useState<FileRecord[]>([]);
  const [newBucket, setNewBucket] = useState('');
  const [isPublic, setIsPublic] = useState(false);
  const [selected, setSelected] = useState<FileRecord | null>(null);
  const [tokenUrl, setTokenUrl] = useState('');
  const [uploadPath, setUploadPath] = useState('/');
  const [metadataText, setMetadataText] = useState('{}');
  const [resumable, setResumable] = useState(false);
  const [pathFilter, setPathFilter] = useState('');
  const [thumbWidth, setThumbWidth] = useState(256);
  const [thumbHeight, setThumbHeight] = useState(256);
  const [error, setError] = useState('');
  const fileInput = useRef<HTMLInputElement>(null);

  const loadBuckets = useCallback(async () => {
    try {
      const bs = await getOpenBase().files.listBuckets();
      setBuckets(bs);
      setBucket((cur) => cur || bs[0]?.name || '');
    } catch (e) {
      setError(errorMessage(e));
    }
  }, []);

  const loadFiles = useCallback(async () => {
    if (!bucket) return;
    try {
      const page = pathFilter
        ? await getOpenBase().files.listFilesInPath(bucket, pathFilter)
        : await getOpenBase().files.listFiles(bucket);
      setFiles(page.files);
    } catch (e) {
      setError(errorMessage(e));
    }
  }, [bucket, pathFilter]);

  useEffect(() => {
    void loadBuckets();
  }, [loadBuckets]);

  useEffect(() => {
    setSelected(null);
    setTokenUrl('');
    void loadFiles();
  }, [loadFiles]);

  async function createBucket() {
    if (!newBucket.trim()) return;
    setError('');
    try {
      await getOpenBase().files.createBucket(newBucket.trim(), isPublic);
      setNewBucket('');
      setIsPublic(false);
      await loadBuckets();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function deleteBucket(name: string) {
    if (!window.confirm(`Delete bucket ${name} and its file metadata?`)) return;
    try {
      await getOpenBase().files.deleteBucket(name);
      if (bucket === name) {
        setBucket('');
        setFiles([]);
      }
      await loadBuckets();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function upload(file: File) {
    if (!bucket) return;
    setError('');
    try {
      const metadata = metadataText.trim()
        ? (JSON.parse(metadataText) as unknown)
        : {};
      const bytes = new Uint8Array(await file.arrayBuffer());
      const opts = { path: uploadPath || '/', metadata };
      if (resumable) {
        await getOpenBase().files.resumableUploadBytes(
          bucket,
          file.name,
          bytes,
          file.type || undefined,
          256 * 1024,
          opts
        );
      } else {
        await getOpenBase().files.uploadBytesWithOptions(
          bucket,
          file.name,
          bytes,
          file.type || undefined,
          opts
        );
      }
      if (fileInput.current) fileInput.current.value = '';
      await loadFiles();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function remove(f: FileRecord) {
    try {
      await getOpenBase().files.deleteFile(bucket, f.id);
      if (selected?.id === f.id) setSelected(null);
      await loadFiles();
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  async function issueToken(f: FileRecord) {
    setError('');
    try {
      const token = await getOpenBase().files.fileToken(bucket, f.id, {});
      setSelected(f);
      setTokenUrl(getOpenBase().files.downloadUrl(bucket, f.id, token.token));
    } catch (e) {
      setError(errorMessage(e));
    }
  }

  const selectedBucket = buckets.find((b) => b.name === bucket);

  return (
    <div className="grid gap-6 xl:grid-cols-[300px_1fr_320px]">
      <div className="flex flex-col gap-4">
        <Panel title="Buckets">
          {buckets.map((b) => (
            <div key={b.name} className="flex items-center gap-1">
              <button
                className={`btn btn-ghost flex-1 justify-start ${bucket === b.name ? 'btn-active' : ''}`}
                onClick={() => setBucket(b.name)}>
                {b.name}
                {b.is_public && (
                  <span className="badge badge-xs badge-success">public</span>
                )}
              </button>
              <button
                className="btn btn-ghost btn-xs text-error"
                onClick={() => void deleteBucket(b.name)}>
                del
              </button>
            </div>
          ))}
          {buckets.length === 0 && (
            <p className="text-base-content/60 text-sm">No buckets yet.</p>
          )}
        </Panel>

        <Panel title="New bucket">
          <input
            className="input input-sm border-base-300 font-mono"
            placeholder="avatars"
            value={newBucket}
            onChange={(e) => setNewBucket(e.target.value)}
          />
          <label className="flex items-center gap-2 text-sm">
            <input
              type="checkbox"
              className="checkbox checkbox-sm"
              checked={isPublic}
              onChange={(e) => setIsPublic(e.target.checked)}
            />
            Public (no auth/token needed to download)
          </label>
          <button
            className="btn btn-primary btn-sm"
            onClick={() => void createBucket()}>
            Create
          </button>
        </Panel>
      </div>

      <div className="flex flex-col gap-4">
        {bucket ? (
          <>
            <Panel title={`Upload to ${bucket}`}>
              <div className="grid gap-2 md:grid-cols-[130px_1fr_120px]">
                <input
                  className="input input-xs border-base-300 font-mono"
                  value={uploadPath}
                  onChange={(e) => setUploadPath(e.target.value)}
                  placeholder="/docs/"
                  title="logical path"
                />
                <input
                  className="input input-xs border-base-300 font-mono"
                  value={metadataText}
                  onChange={(e) => setMetadataText(e.target.value)}
                  placeholder='{"owner":"demo"}'
                  title="metadata JSON"
                />
                <label className="flex items-center gap-1 text-xs">
                  <input
                    className="checkbox checkbox-xs"
                    type="checkbox"
                    checked={resumable}
                    onChange={(e) => setResumable(e.target.checked)}
                  />
                  resumable chunks
                </label>
              </div>
              <input
                ref={fileInput}
                type="file"
                className="file-input file-input-sm border-base-300"
                onChange={(e) => {
                  const f = e.target.files?.[0];
                  if (f) void upload(f);
                }}
              />
              <ErrorAlert error={error} />
            </Panel>

            <div className="flex items-center gap-2">
              <input
                className="input input-xs border-base-300 w-44 font-mono"
                placeholder="filter path, e.g. /docs/"
                value={pathFilter}
                onChange={(e) => setPathFilter(e.target.value)}
              />
              {pathFilter && (
                <button
                  className="btn btn-ghost btn-xs"
                  onClick={() => setPathFilter('')}>
                  clear
                </button>
              )}
            </div>

            <div className="rounded-box border-base-300 bg-base-100 overflow-x-auto border">
              <table className="table">
                <thead>
                  <tr>
                    <th>Preview</th>
                    <th>Filename</th>
                    <th>Path</th>
                    <th>Type</th>
                    <th>Size</th>
                    <th>Uploaded</th>
                    <th />
                  </tr>
                </thead>
                <tbody>
                  {files.map((f) => {
                    const url = getOpenBase().files.downloadUrl(bucket, f.id);
                    const image =
                      f.mime_type.startsWith('image/') &&
                      selectedBucket?.is_public;
                    return (
                      <tr
                        key={f.id}
                        className={selected?.id === f.id ? 'bg-base-200' : ''}>
                        <td>
                          {image ? (
                            // eslint-disable-next-line @next/next/no-img-element
                            <img
                              className="border-base-300 h-10 w-10 rounded border object-cover"
                              src={url}
                              alt={f.filename}
                            />
                          ) : (
                            <span className="badge badge-xs badge-ghost">
                              {f.mime_type.split('/')[0]}
                            </span>
                          )}
                        </td>
                        <td className="font-mono text-sm">{f.filename}</td>
                        <td className="font-mono text-xs">{f.path || '/'}</td>
                        <td className="text-xs">{f.mime_type}</td>
                        <td className="text-xs">
                          {(f.size / 1024).toFixed(1)} KB
                        </td>
                        <td className="text-xs">{timeAgo(f.created_at)}</td>
                        <td className="flex gap-1">
                          <button
                            className="btn btn-ghost btn-xs"
                            onClick={() => {
                              setSelected(f);
                              setTokenUrl('');
                            }}>
                            inspect
                          </button>
                          <a
                            className="btn btn-ghost btn-xs"
                            href={url}
                            target="_blank"
                            rel="noreferrer">
                            open
                          </a>
                          <button
                            className="btn btn-ghost btn-xs"
                            onClick={() => void issueToken(f)}>
                            token
                          </button>
                          <button
                            className="btn btn-ghost btn-xs text-error"
                            onClick={() => void remove(f)}>
                            del
                          </button>
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
              {files.length === 0 && <Empty>No files</Empty>}
            </div>
          </>
        ) : (
          <div className="alert">Create a bucket on the left.</div>
        )}
      </div>

      <Panel title="File details">
        {!selected && <Empty>Select a file.</Empty>}
        {selected && (
          <>
            <JsonPreview value={selected} />
            <Field label="Public/authorized URL">
              <input
                className="input input-xs border-base-300 w-full font-mono"
                readOnly
                value={
                  tokenUrl ||
                  getOpenBase().files.downloadUrl(bucket, selected.id)
                }
              />
            </Field>
            <div className="flex gap-2">
              <CopyButton
                text={
                  tokenUrl ||
                  getOpenBase().files.downloadUrl(bucket, selected.id)
                }
                label="copy URL"
              />
              <button
                className="btn btn-outline btn-xs"
                onClick={() => void issueToken(selected)}>
                new token
              </button>
            </div>
            {selected.mime_type.startsWith('image/') && (
              <div className="border-base-300 flex flex-col gap-2 rounded border p-2">
                <div className="flex items-center gap-2 text-xs">
                  <span>Resize</span>
                  <input
                    className="input input-xs border-base-300 w-16"
                    type="number"
                    value={thumbWidth}
                    onChange={(e) =>
                      setThumbWidth(Number(e.target.value) || 256)
                    }
                  />
                  ×
                  <input
                    className="input input-xs border-base-300 w-16"
                    type="number"
                    value={thumbHeight}
                    onChange={(e) =>
                      setThumbHeight(Number(e.target.value) || 256)
                    }
                  />
                  <CopyButton
                    text={`${getOpenBase().files.downloadUrl(bucket, selected.id)}/thumb?width=${thumbWidth}&height=${thumbHeight}`}
                    label="copy thumb URL"
                  />
                </div>
              </div>
            )}
            <p className="text-base-content/60 text-xs">
              Protected files need a short-lived token. Downloads support
              Range/HEAD; resumable uploads are idempotent by server offset;
              thumbnails accept width/height for image uploads.
            </p>
          </>
        )}
      </Panel>
    </div>
  );
}
