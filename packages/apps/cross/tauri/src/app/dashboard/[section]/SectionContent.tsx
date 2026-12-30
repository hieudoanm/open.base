'use client';

import AuthTab from '@/components/dashboard/AuthTab';
import CacheTab from '@/components/dashboard/CacheTab';
import CollectionsTab from '@/components/dashboard/CollectionsTab';
import CronTab from '@/components/dashboard/CronTab';
import FilesTab from '@/components/dashboard/FilesTab';
import FlagsTab from '@/components/dashboard/FlagsTab';
import FunctionsTab from '@/components/dashboard/FunctionsTab';
import LogsTab from '@/components/dashboard/LogsTab';
import NotificationsTab from '@/components/dashboard/NotificationsTab';
import PubSubTab from '@/components/dashboard/PubSubTab';
import RealtimeTab from '@/components/dashboard/RealtimeTab';
import RecordsTab from '@/components/dashboard/RecordsTab';
import SecretsTab from '@/components/dashboard/SecretsTab';
import SettingsTab from '@/components/dashboard/SettingsTab';
import WebSocketsTab from '@/components/dashboard/WebSocketsTab';
import WebhooksTab from '@/components/dashboard/WebhooksTab';
import type { SectionId } from '@/lib/studio-nav';

export default function SectionContent({ section }: { section: SectionId }) {
  if (section === 'auth') return <AuthTab />;
  if (section === 'records') return <RecordsTab />;
  if (section === 'collections') return <CollectionsTab />;
  if (section === 'files') return <FilesTab />;
  if (section === 'realtime') return <RealtimeTab />;
  if (section === 'websockets') return <WebSocketsTab />;
  if (section === 'pubsub') return <PubSubTab />;
  if (section === 'notifications') return <NotificationsTab />;
  if (section === 'functions') return <FunctionsTab />;
  if (section === 'flags') return <FlagsTab />;
  if (section === 'webhooks') return <WebhooksTab />;
  if (section === 'cron') return <CronTab />;
  if (section === 'cache') return <CacheTab />;
  if (section === 'secrets') return <SecretsTab />;
  if (section === 'logs') return <LogsTab />;
  if (section === 'settings') return <SettingsTab />;
  return null;
}
