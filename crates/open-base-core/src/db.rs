//! SQLite storage: schema, migrations and per-domain query helpers.
//!
//! Split by domain under `db/`; every public name is re-exported here so
//! callers keep using `open_base_core::db::*` unchanged.

mod api_keys;
mod cache;
mod collections;
mod core;
mod cron;
mod files;
mod flags;
mod fts;
mod functions;
mod logs;
mod migrate;
mod migrations;
mod notifications;
mod passkeys;
mod pubsub;
mod records;
mod records_query;
mod schema;
mod secrets;
mod sessions;
mod settings;
mod transfer;
mod uploads;
mod users;
mod validate;
mod webhooks;
mod ws;

pub use api_keys::*;
pub use cache::*;
pub use collections::*;
pub use core::*;
pub use cron::*;
pub use files::*;
pub use flags::*;
pub use fts::*;
pub use functions::*;
pub use logs::*;
pub use migrate::*;
pub use migrations::*;
pub use notifications::*;
pub use passkeys::*;
pub use pubsub::*;
pub use records::*;
pub use records_query::*;
pub use schema::*;
pub use secrets::*;
pub use sessions::*;
pub use settings::*;
pub use transfer::*;
pub use uploads::*;
pub use users::*;
pub use validate::*;
pub use webhooks::*;
pub use ws::*;

#[cfg(test)]
mod tests;
