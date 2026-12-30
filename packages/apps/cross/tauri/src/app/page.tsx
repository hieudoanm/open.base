import Link from 'next/link';

const FEATURES = [
  {
    title: 'Authentication',
    body: 'Email/password JWT, anonymous users, OTP, OAuth2, TOTP MFA, refresh tokens, email verification and impersonation.',
  },
  {
    title: 'Database studio',
    body: 'Schemaless collections, JSON-schema validation, PocketBase-style access rules, search/filter/sort/expand and pagination.',
  },
  {
    title: 'Realtime',
    body: 'WebSocket record events with oldRecord diffs, subscription filters, presence, connection audit and server-side broadcasts.',
  },
  {
    title: 'File storage',
    body: 'Public and protected buckets, multipart upload, image thumbnails, expiring download tokens and record-bound access.',
  },
  {
    title: 'Edge functions',
    body: 'Deploy and invoke JavaScript functions with authenticated request context directly from the built-in runtime.',
  },
  {
    title: 'Feature flags',
    body: 'Boolean flags, JSON payloads and attribute targeting rules with server-side evaluation.',
  },
  {
    title: 'Automation',
    body: 'Webhooks with delivery logs, cron jobs with execution history, pub/sub topics and cache operations.',
  },
  {
    title: 'Operations',
    body: 'Encrypted secrets, RBAC, application logs, notifications, settings, backups, import/export, DBML and OpenAPI.',
  },
];

export default function Home() {
  return (
    <main className="mx-auto max-w-4xl px-6 py-16">
      <div className="mockup-code mb-8">
        <pre data-prefix="$">
          <code>open-base serve --port 8090</code>
        </pre>
      </div>

      <h1 className="text-4xl font-bold">OpenBase demo</h1>
      <p className="text-base-content/70 mt-3 max-w-2xl">
        OpenBase Studio — a Supabase/PocketBase-style control plane for the
        single-binary OpenBase backend. Manage data, auth, storage, realtime,
        functions, automation and operations from real routed pages backed by
        the Rust SDK.
      </p>

      <div className="mt-8 flex gap-3">
        <Link href="/login" className="btn btn-primary">
          Open Studio
        </Link>
        <a
          href="http://localhost:8090/api/docs"
          target="_blank"
          rel="noreferrer"
          className="btn btn-outline">
          API docs ↗
        </a>
      </div>

      <div className="mt-12 grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        {FEATURES.map((f) => (
          <div
            key={f.title}
            className="card border-base-300 bg-base-100 border">
            <div className="card-body">
              <h2 className="card-title text-lg">{f.title}</h2>
              <p className="text-base-content/70 text-sm">{f.body}</p>
            </div>
          </div>
        ))}
      </div>

      <p className="text-base-content/50 mt-10 text-sm">
        Server URL: <code>NEXT_PUBLIC_OPEN_BASE_URL</code> (default{' '}
        <code>http://localhost:8090</code>)
      </p>
    </main>
  );
}
