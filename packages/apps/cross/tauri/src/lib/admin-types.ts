export interface Permission {
  id: string;
  user_id: string;
  collection: string;
  role: string;
  created_at: string;
  updated_at: string;
}

export interface UsersPage {
  users: import('@open-base/sdk').User[];
  total: number;
  page: number;
  per_page: number;
  total_pages: number;
}

export interface UserRules {
  list_rule?: string;
  view_rule?: string;
  create_rule?: string;
  update_rule?: string;
  delete_rule?: string;
}

export interface Webhook {
  id: string;
  name: string;
  url: string;
  events: string[];
  secret: string;
  is_active: boolean;
  created_at: string;
  updated_at: string;
}

export interface WebhookLog {
  id: string;
  webhook_id: string;
  event: string;
  url: string;
  request_body: string;
  response_status: number;
  response_body: string;
  error: string;
  status: string;
  created_at: string;
}

export interface Secret {
  id: string;
  name: string;
  value?: string;
  scope: string;
  created_at: string;
  updated_at: string;
}

export interface CronJob {
  id: string;
  name: string;
  schedule: string;
  command: string;
  method: string;
  headers: string;
  body: string;
  is_active: boolean;
  last_run_at: string;
  last_run_status: string;
  created_at: string;
  updated_at: string;
}

export interface CronJobLog {
  id: string;
  cronjob_id: string;
  started_at: string;
  finished_at: string;
  duration_ms: number;
  status: string;
  output: string;
  error: string;
}

export interface CacheEntry {
  key: string;
  value: string;
  ttl: number;
  expires_at: string;
  created_at: string;
  updated_at: string;
}

export interface LogEntry {
  id: string;
  level: string;
  message: string;
  meta: string;
  created_at: string;
}

export interface Notification {
  id: string;
  title: string;
  body: string;
  type: string;
  is_read: boolean;
  created_at: string;
}

export interface PubSubTopic {
  id: string;
  name: string;
  created_at: string;
}

export interface PubSubMessage {
  id: string;
  topic_id: string;
  body: string;
  created_at: string;
}

export interface WSConnection {
  id: string;
  remote_addr: string;
  path: string;
  user_agent: string;
  connected_at: string;
  disconnected_at: string;
  is_active: boolean;
  created_at: string;
}

export interface WSMessage {
  id: string;
  connection_id: string;
  direction: string;
  content: string;
  created_at: string;
}

export interface TransferSummary {
  collections: number;
  records: number;
  buckets: number;
  files: number;
}
