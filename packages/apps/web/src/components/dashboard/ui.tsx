import type { ReactNode } from 'react';
import { useState } from 'react';

export function Panel({
  title,
  children,
  actions,
  className = '',
}: {
  title: string;
  children: ReactNode;
  actions?: ReactNode;
  className?: string;
}) {
  return (
    <section className={`card border-base-300 bg-base-100 border ${className}`}>
      <div className="card-body gap-3 p-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="card-title text-base">{title}</h2>
          {actions}
        </div>
        {children}
      </div>
    </section>
  );
}

export function ErrorAlert({ error }: { error: string }) {
  if (!error) return null;
  return <div className="alert alert-error py-2 text-sm">{error}</div>;
}

export function Empty({ children }: { children: ReactNode }) {
  return (
    <div className="text-base-content/50 rounded-box border-base-300 border border-dashed py-8 text-center text-sm">
      {children}
    </div>
  );
}

export function JsonPreview({ value }: { value: unknown }) {
  return (
    <pre className="bg-base-200 rounded-box max-h-72 overflow-auto p-3 font-mono text-xs break-all whitespace-pre-wrap">
      {JSON.stringify(value, null, 2)}
    </pre>
  );
}

export function CopyButton({
  text,
  label = 'copy',
}: {
  text: string;
  label?: string;
}) {
  const [copied, setCopied] = useState(false);
  return (
    <button
      type="button"
      className="btn btn-ghost btn-xs"
      onClick={() => {
        void navigator.clipboard?.writeText(text);
        setCopied(true);
        setTimeout(() => setCopied(false), 1000);
      }}>
      {copied ? 'copied' : label}
    </button>
  );
}

export function Field({
  label,
  children,
  className = '',
}: {
  label: string;
  children: ReactNode;
  className?: string;
}) {
  return (
    <fieldset className={`fieldset ${className}`}>
      <legend className="fieldset-legend text-xs">{label}</legend>
      {children}
    </fieldset>
  );
}
