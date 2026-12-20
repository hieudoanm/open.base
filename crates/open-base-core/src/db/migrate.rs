//! Schema migrations — all `CREATE TABLE IF NOT EXISTS` + column backfills.

use rusqlite::Connection;

use super::schema::ensure_column;
use crate::models::*;

pub fn migrate_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _collections (
            name       TEXT PRIMARY KEY,
            schema     TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _users (
            id         TEXT PRIMARY KEY,
            email      TEXT UNIQUE NOT NULL,
            password   TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _buckets (
            name       TEXT PRIMARY KEY,
            is_public  INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _files (
            id         TEXT PRIMARY KEY,
            bucket     TEXT NOT NULL,
            filename   TEXT NOT NULL,
            mime_type  TEXT NOT NULL DEFAULT 'application/octet-stream',
            size       INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _webhooks (
            id           TEXT PRIMARY KEY,
            name         TEXT NOT NULL,
            url          TEXT NOT NULL,
            events       TEXT NOT NULL DEFAULT '[]',
            secret       TEXT NOT NULL DEFAULT '',
            is_active    INTEGER NOT NULL DEFAULT 1,
            created_at   TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at   TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _webhook_logs (
            id              TEXT PRIMARY KEY,
            webhook_id      TEXT NOT NULL,
            event           TEXT NOT NULL,
            url             TEXT NOT NULL,
            request_body    TEXT NOT NULL DEFAULT '',
            response_status INTEGER NOT NULL DEFAULT 0,
            response_body   TEXT NOT NULL DEFAULT '',
            error           TEXT NOT NULL DEFAULT '',
            status          TEXT NOT NULL DEFAULT '',
            created_at      TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _functions (
            name       TEXT PRIMARY KEY,
            code       TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _secrets (
            id           TEXT PRIMARY KEY,
            name         TEXT NOT NULL,
            value        TEXT NOT NULL,
            scope        TEXT NOT NULL DEFAULT 'general',
            created_at   TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at   TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _ws_connections (
            id              TEXT PRIMARY KEY,
            remote_addr     TEXT NOT NULL,
            path            TEXT NOT NULL DEFAULT '/',
            user_agent      TEXT NOT NULL DEFAULT '',
            connected_at    TEXT NOT NULL,
            disconnected_at TEXT NOT NULL DEFAULT '',
            is_active       INTEGER NOT NULL DEFAULT 1,
            created_at      TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _ws_messages (
            id            TEXT PRIMARY KEY,
            connection_id TEXT,
            direction     TEXT NOT NULL,
            content       TEXT NOT NULL,
            created_at    TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _cache (
            key        TEXT PRIMARY KEY,
            value      TEXT NOT NULL,
            ttl        INTEGER NOT NULL DEFAULT 0,
            expires_at TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )
    .map_err(|e| AppError::Internal(format!("migrate: {e}")))?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS _notifications (
            id         TEXT PRIMARY KEY,
            title      TEXT NOT NULL,
            body       TEXT NOT NULL DEFAULT '',
            type       TEXT NOT NULL DEFAULT 'info',
            is_read    INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
        [],
    )
    .map_err(|e| AppError::Internal(format!("migrate: {e}")))?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS _logs (
            id         TEXT PRIMARY KEY,
            level      TEXT NOT NULL DEFAULT 'info',
            message    TEXT NOT NULL,
            meta       TEXT NOT NULL DEFAULT '{}',
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
        [],
    )
    .map_err(|e| AppError::Internal(format!("migrate: {e}")))?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS _pubsub_topics (
            id         TEXT PRIMARY KEY,
            name       TEXT UNIQUE NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
        [],
    )
    .map_err(|e| AppError::Internal(format!("migrate: {e}")))?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS _pubsub_messages (
            id         TEXT PRIMARY KEY,
            topic_id   TEXT NOT NULL,
            body       TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            FOREIGN KEY (topic_id) REFERENCES _pubsub_topics(id) ON DELETE CASCADE
        );",
        [],
    )
    .map_err(|e| AppError::Internal(format!("migrate: {e}")))?;

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _permissions (
            id         TEXT PRIMARY KEY,
            user_id    TEXT NOT NULL,
            collection TEXT NOT NULL,
            role       TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now')),
            UNIQUE(user_id, collection)
        );",
    )
    .map_err(|e| AppError::Internal(format!("migrate: {e}")))?;

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS _cronjobs (
            id              TEXT PRIMARY KEY,
            name            TEXT NOT NULL,
            schedule        TEXT NOT NULL,
            command         TEXT NOT NULL,
            method          TEXT NOT NULL DEFAULT 'GET',
            headers         TEXT NOT NULL DEFAULT '',
            body            TEXT NOT NULL DEFAULT '',
            is_active       INTEGER NOT NULL DEFAULT 1,
            last_run_at     TEXT NOT NULL DEFAULT '',
            last_run_status TEXT NOT NULL DEFAULT '',
            created_at      TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at      TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _settings (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL DEFAULT ''
        );
        CREATE TABLE IF NOT EXISTS _flags (
            name        TEXT PRIMARY KEY,
            enabled     INTEGER NOT NULL DEFAULT 0,
            rules       TEXT NOT NULL DEFAULT '[]',
            payload     TEXT NOT NULL DEFAULT 'null',
            description TEXT NOT NULL DEFAULT '',
            created_at  TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS _cronjob_logs (
            id          TEXT PRIMARY KEY,
            cronjob_id  TEXT NOT NULL,
            started_at  TEXT NOT NULL,
            finished_at TEXT NOT NULL,
            duration_ms INTEGER NOT NULL DEFAULT 0,
            status      TEXT NOT NULL DEFAULT '',
            output      TEXT NOT NULL DEFAULT '',
            error       TEXT NOT NULL DEFAULT ''
        );
        CREATE TABLE IF NOT EXISTS _auth_sessions (
            id                 TEXT PRIMARY KEY,
            user_id            TEXT NOT NULL,
            refresh_token_hash TEXT NOT NULL,
            user_agent         TEXT NOT NULL DEFAULT '',
            ip                 TEXT NOT NULL DEFAULT '',
            created_at         TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at         TEXT NOT NULL DEFAULT (datetime('now')),
            last_used_at       TEXT NOT NULL DEFAULT '',
            expires_at         TEXT NOT NULL,
            revoked_at         TEXT NOT NULL DEFAULT ''
        );
        CREATE INDEX IF NOT EXISTS idx_auth_sessions_user ON _auth_sessions(user_id);
        CREATE INDEX IF NOT EXISTS idx_auth_sessions_refresh_hash ON _auth_sessions(refresh_token_hash);
        CREATE TABLE IF NOT EXISTS _migrations (
            id         TEXT PRIMARY KEY,
            name       TEXT NOT NULL DEFAULT '',
            version    INTEGER NOT NULL DEFAULT 1,
            hash       TEXT NOT NULL,
            payload    TEXT NOT NULL DEFAULT '{}',
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE INDEX IF NOT EXISTS idx_migrations_hash ON _migrations(hash);
        CREATE TABLE IF NOT EXISTS _function_logs (
            id            TEXT PRIMARY KEY,
            function_name TEXT NOT NULL,
            status        TEXT NOT NULL,
            input         TEXT NOT NULL DEFAULT '',
            result        TEXT NOT NULL DEFAULT '',
            error         TEXT NOT NULL DEFAULT '',
            duration_ms   INTEGER NOT NULL DEFAULT 0,
            user_id       TEXT NOT NULL DEFAULT '',
            created_at    TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE INDEX IF NOT EXISTS idx_function_logs_name ON _function_logs(function_name, created_at);
        CREATE TABLE IF NOT EXISTS _api_keys (
            id           TEXT PRIMARY KEY,
            user_id      TEXT NOT NULL,
            name         TEXT NOT NULL,
            prefix       TEXT NOT NULL,
            key_hash     TEXT UNIQUE NOT NULL,
            scopes       TEXT NOT NULL DEFAULT '[]',
            expires_at   TEXT,
            revoked_at   TEXT,
            last_used_at TEXT,
            created_at   TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE INDEX IF NOT EXISTS idx_api_keys_user ON _api_keys(user_id);
        CREATE TABLE IF NOT EXISTS _passkeys (
            id            TEXT PRIMARY KEY,
            user_id       TEXT NOT NULL,
            name          TEXT NOT NULL DEFAULT '',
            credential_id TEXT UNIQUE NOT NULL,
            credential    TEXT NOT NULL,
            created_at    TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at    TEXT NOT NULL DEFAULT (datetime('now')),
            last_used_at  TEXT
        );
        CREATE TABLE IF NOT EXISTS _passkey_challenges (
            id         TEXT PRIMARY KEY,
            user_id    TEXT NOT NULL DEFAULT '',
            kind       TEXT NOT NULL,
            state      TEXT NOT NULL,
            expires_at TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );
        CREATE INDEX IF NOT EXISTS idx_passkeys_user ON _passkeys(user_id);
        CREATE TABLE IF NOT EXISTS _upload_sessions (
            id         TEXT PRIMARY KEY,
            user_id    TEXT NOT NULL,
            bucket     TEXT NOT NULL,
            filename   TEXT NOT NULL,
            mime_type  TEXT NOT NULL DEFAULT 'application/octet-stream',
            total_size INTEGER NOT NULL DEFAULT 0,
            offset     INTEGER NOT NULL DEFAULT 0,
            path       TEXT NOT NULL DEFAULT '/',
            metadata   TEXT NOT NULL DEFAULT '{}',
            status     TEXT NOT NULL DEFAULT 'uploading',
            file_id    TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )
    .map_err(|e| AppError::Internal(format!("migrate: {e}")))?;

    for (table, column, decl) in [
        ("_collections", "list_rule", "TEXT NOT NULL DEFAULT ''"),
        ("_collections", "view_rule", "TEXT NOT NULL DEFAULT ''"),
        ("_collections", "create_rule", "TEXT NOT NULL DEFAULT ''"),
        ("_collections", "update_rule", "TEXT NOT NULL DEFAULT ''"),
        ("_collections", "delete_rule", "TEXT NOT NULL DEFAULT ''"),
        ("_collections", "type", "TEXT NOT NULL DEFAULT 'records'"),
        ("_users", "data", "TEXT NOT NULL DEFAULT '{}'"),
        ("_users", "verified", "INTEGER NOT NULL DEFAULT 0"),
        ("_users", "reset_token", "TEXT"),
        ("_users", "reset_expires", "TEXT"),
        ("_users", "verify_token", "TEXT"),
        ("_users", "verify_expires", "TEXT"),
        ("_users", "otp_code", "TEXT"),
        ("_users", "otp_expires", "TEXT"),
        ("_users", "mfa_secret", "TEXT"),
        ("_users", "mfa_enabled", "INTEGER NOT NULL DEFAULT 0"),
        ("_files", "path", "TEXT NOT NULL DEFAULT '/'"),
        ("_files", "metadata", "TEXT NOT NULL DEFAULT '{}'"),
        ("_upload_sessions", "user_id", "TEXT NOT NULL DEFAULT ''"),
        (
            "_functions",
            "invocation_policy",
            "TEXT NOT NULL DEFAULT 'authenticated'",
        ),
        ("_functions", "timeout_ms", "INTEGER NOT NULL DEFAULT 5000"),
        ("_functions", "allow_fetch", "INTEGER NOT NULL DEFAULT 0"),
        ("_functions", "allow_write", "INTEGER NOT NULL DEFAULT 0"),
        ("_functions", "allow_secrets", "INTEGER NOT NULL DEFAULT 0"),
        ("_functions", "fetch_hosts", "TEXT NOT NULL DEFAULT ''"),
    ] {
        ensure_column(conn, table, column, decl)?;
    }

    Ok(())
}
