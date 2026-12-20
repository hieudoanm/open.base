//! Field-level access controls declared in rich collection schemas.
//!
//! `read_rule` fields are removed from API responses when the expression is
//! false for the caller. `write_rule` rejects creating/changing that field.
//! Collection admins bypass field rules, matching collection record rules.

use serde_json::Value;

use super::*;
use open_base_core::db;

fn candidate_view(id: &str, data: &Value, created_at: &str, updated_at: &str) -> Value {
    db::record_view(&Record {
        id: id.to_string(),
        data: data.clone(),
        created_at: created_at.to_string(),
        updated_at: updated_at.to_string(),
    })
}

fn rule_allows(rule: &str, view: &Value, auth: &Value) -> bool {
    rule.trim().is_empty() || open_base_core::filter::eval(rule, view, auth).unwrap_or(false)
}

/// Removes fields whose schema `read_rule` does not authorize `auth`.
pub fn apply_field_read_rules(
    conn: &rusqlite::Connection,
    collection_name: &str,
    schema: &str,
    record: &mut Record,
    auth: &Value,
    user_id: &str,
) -> std::result::Result<(), AppError> {
    if schema.is_empty() || schema == "{}" {
        return Ok(());
    }
    if rbac::is_admin(conn, user_id, collection_name)? {
        return Ok(());
    }
    let fields = db::parse_schema_fields(schema)?;
    if fields.iter().all(|f| f.read_rule.trim().is_empty()) {
        return Ok(());
    }
    let view = db::record_view(record);
    let Some(obj) = record.data.as_object_mut() else {
        return Ok(());
    };
    for field in fields {
        if !field.read_rule.trim().is_empty() && !rule_allows(&field.read_rule, &view, auth) {
            obj.remove(&field.name);
        }
    }
    Ok(())
}

pub fn apply_field_read_rules_page(
    conn: &rusqlite::Connection,
    collection_name: &str,
    schema: &str,
    records: &mut [Record],
    auth: &Value,
    user_id: &str,
) -> std::result::Result<(), AppError> {
    for record in records {
        apply_field_read_rules(conn, collection_name, schema, record, auth, user_id)?;
    }
    Ok(())
}

/// Enforces schema `write_rule`s against the final candidate document.
/// `existing` is `None` on create; on update, only fields whose values change
/// need permission. Admins bypass.
#[allow(clippy::too_many_arguments)]
pub fn enforce_field_write_rules(
    conn: &rusqlite::Connection,
    collection_name: &str,
    schema: &str,
    id: &str,
    next: &Value,
    existing: Option<&Record>,
    auth: &Value,
    user_id: &str,
) -> std::result::Result<(), AppError> {
    if schema.is_empty() || schema == "{}" || rbac::is_admin(conn, user_id, collection_name)? {
        return Ok(());
    }
    let fields = db::parse_schema_fields(schema)?;
    if fields.iter().all(|f| f.write_rule.trim().is_empty()) {
        return Ok(());
    }
    let (created, updated) = existing
        .map(|r| (r.created_at.as_str(), r.updated_at.as_str()))
        .unwrap_or(("", ""));
    let view = candidate_view(id, next, created, updated);
    for field in fields {
        if field.write_rule.trim().is_empty() {
            continue;
        }
        let next_value = next.get(&field.name);
        let changed = match existing {
            None => next_value.is_some(),
            Some(old) => old.data.get(&field.name) != next_value,
        };
        if changed && !rule_allows(&field.write_rule, &view, auth) {
            return Err(AppError::Forbidden(format!(
                "write rule denied access to field '{}'",
                field.name
            )));
        }
    }
    Ok(())
}
