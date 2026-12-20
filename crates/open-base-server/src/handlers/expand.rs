//! `?expand=` relation resolution for record lists.

use std::collections::HashMap;

use serde_json::Value;

use super::*;

fn relation_targets(schema: &str) -> HashMap<String, String> {
    db::parse_schema_fields(schema)
        .unwrap_or_default()
        .into_iter()
        .filter(|field| field.type_name == "relation")
        .filter_map(|field| field.relation.map(|target| (field.name, target)))
        .collect()
}

fn legacy_lookup(
    conn: &rusqlite::Connection,
    field: &str,
    value: &str,
) -> std::result::Result<Option<(String, String)>, AppError> {
    if let Some((collection, id)) = value.split_once(':') {
        return Ok(Some((collection.to_string(), id.to_string())));
    }
    if db::get_collection(conn, field)?.is_some() {
        return Ok(Some((field.to_string(), value.to_string())));
    }
    Ok(None)
}

/// A target row is embedded only when the caller can read that target
/// collection and every non-empty row rule accepts the row. Authorization
/// failures fail closed by omitting the expansion rather than failing the
/// whole base-collection list.
fn target_visible(
    conn: &rusqlite::Connection,
    collection: &Collection,
    record: &Record,
    auth: &Value,
    user_id: &str,
) -> bool {
    if rbac::require_role(conn, user_id, &collection.name, "viewer").is_err() {
        return false;
    }
    let view = db::record_view(record);
    for rule in [&collection.view_rule, &collection.list_rule] {
        if rule.trim().is_empty() {
            continue;
        }
        if rbac::check_rule_view(conn, collection, rule, &view, auth, user_id).is_err() {
            return false;
        }
    }
    true
}

/// Applies `expand` to a page of records. Rich schema relation fields resolve
/// against their declared target collection; legacy `"collection:id"` values
/// and bare ids for same-named collections remain supported. Every target is
/// authorized and field-masked per caller before it is embedded.
pub fn expand_records(
    conn: &rusqlite::Connection,
    collection: &Collection,
    records: &mut [Record],
    expand: &str,
    auth: &Value,
    user_id: &str,
) -> std::result::Result<(), AppError> {
    let relation_targets = relation_targets(&collection.schema);
    for field in expand.split(',').map(str::trim).filter(|f| !f.is_empty()) {
        let declared_target = relation_targets.get(field);
        let mut lookups: Vec<(usize, String, String)> = Vec::new();
        for (i, rec) in records.iter().enumerate() {
            let Some(Value::String(value)) = rec.data.get(field) else {
                continue;
            };
            let lookup = if let Some(target) = declared_target {
                Some((target.clone(), value.clone()))
            } else {
                legacy_lookup(conn, field, value)?
            };
            if let Some((target_collection, target_id)) = lookup {
                lookups.push((i, target_collection, target_id));
            }
        }

        for (i, target_collection, target_id) in lookups {
            let Some(target_collection_model) = db::get_collection(conn, &target_collection)?
            else {
                continue;
            };
            let Some(mut target) = db::get_record(conn, &target_collection, &target_id)? else {
                continue;
            };
            if !target_visible(conn, &target_collection_model, &target, auth, user_id) {
                continue;
            }
            apply_field_read_rules(
                conn,
                &target_collection,
                &target_collection_model.schema,
                &mut target,
                auth,
                user_id,
            )?;
            let entry = serde_json::json!({
                "id": target.id,
                "collection": target_collection,
                "data": target.data,
                "created": target.created_at,
                "updated": target.updated_at,
            });
            if let Some(obj) = records[i].data.as_object_mut() {
                obj.insert(format!("expand_{field}"), entry);
            }
        }
    }
    Ok(())
}
