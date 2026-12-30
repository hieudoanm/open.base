export const SECTION_IDS = [
  'overview',
  'auth',
  'records',
  'collections',
  'files',
  'realtime',
  'websockets',
  'pubsub',
  'notifications',
  'functions',
  'flags',
  'webhooks',
  'cron',
  'cache',
  'secrets',
  'logs',
  'settings',
] as const;

export type SectionId = (typeof SECTION_IDS)[number];

export function isSectionId(value: string): value is SectionId {
  return SECTION_IDS.includes(value as SectionId);
}

export function sectionHref(id: SectionId): string {
  return id === 'overview' ? '/dashboard' : `/dashboard/${id}`;
}

export const STUDIO_NAV: {
  group: string;
  items: { id: SectionId; label: string }[];
}[] = [
  {
    group: 'Start',
    items: [{ id: 'overview', label: 'Overview' }],
  },
  {
    group: 'Backend',
    items: [
      { id: 'auth', label: 'Auth & RBAC' },
      { id: 'records', label: 'Records' },
      { id: 'collections', label: 'Collections' },
      { id: 'files', label: 'Storage' },
    ],
  },
  {
    group: 'Realtime',
    items: [
      { id: 'realtime', label: 'Subscriptions' },
      { id: 'websockets', label: 'Connections' },
      { id: 'pubsub', label: 'Pub/Sub' },
      { id: 'notifications', label: 'Notifications' },
    ],
  },
  {
    group: 'Platform',
    items: [
      { id: 'functions', label: 'Functions' },
      { id: 'flags', label: 'Feature flags' },
      { id: 'webhooks', label: 'Webhooks' },
      { id: 'cron', label: 'Cron jobs' },
      { id: 'cache', label: 'Cache' },
      { id: 'secrets', label: 'Secrets' },
    ],
  },
  {
    group: 'Operations',
    items: [
      { id: 'logs', label: 'Logs' },
      { id: 'settings', label: 'Settings & data' },
    ],
  },
];
