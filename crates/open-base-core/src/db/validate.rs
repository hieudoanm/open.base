use serde_json::Value;

use crate::models::*;

/// Parsed metadata for one collection-schema field. Supports the legacy
/// `"name?": "string"` form and the richer object form:
/// `{"type":"string","required":true,"unique":true,"index":true,
///   "default":"x","relation":"users","read_rule":"...","write_rule":"..."}`.
#[derive(Debug, Clone)]
pub struct SchemaField {
    pub name: String,
    pub type_name: String,
    pub required: bool,
    pub unique: bool,
    pub index: bool,
    pub default: Option<Value>,
    /// Target collection for `type = "relation"`.
    pub relation: Option<String>,
    pub read_rule: String,
    pub write_rule: String,
}

pub(super) fn validate_field(value: &Value, type_str: &str, field_name: &str) -> Option<String> {
    match type_str {
        "string" | "relation" => {
            if !value.is_string() {
                Some(format!("field '{field_name}' must be a string"))
            } else {
                None
            }
        }
        "number" => {
            if !value.is_number() {
                Some(format!("field '{field_name}' must be a number"))
            } else {
                None
            }
        }
        "integer" => match value.as_f64() {
            Some(f) if f.fract() == 0.0 => None,
            _ => Some(format!("field '{field_name}' must be an integer")),
        },
        "boolean" => {
            if !value.is_boolean() {
                Some(format!("field '{field_name}' must be a boolean"))
            } else {
                None
            }
        }
        "array" => {
            if !value.is_array() {
                Some(format!("field '{field_name}' must be an array"))
            } else {
                None
            }
        }
        "object" => {
            if !value.is_object() {
                Some(format!("field '{field_name}' must be an object"))
            } else {
                None
            }
        }
        "email" => match value.as_str() {
            Some(s) if s.contains('@') => None,
            _ => Some(format!("field '{field_name}' must be a valid email")),
        },
        "url" => match value.as_str() {
            Some(s) if s.starts_with("http://") || s.starts_with("https://") => None,
            _ => Some(format!("field '{field_name}' must be a valid URL")),
        },
        _ => None,
    }
}

const SCHEMA_TYPES: &[&str] = &[
    "string", "number", "integer", "boolean", "array", "object", "email", "url", "relation",
];

fn bool_meta(map: &serde_json::Map<String, Value>, key: &str) -> bool {
    map.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn string_meta(map: &serde_json::Map<String, Value>, key: &str) -> String {
    map.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

/// Parses a schema string into normalized field metadata.
pub fn parse_schema_fields(schema: &str) -> Result<Vec<SchemaField>> {
    if schema.is_empty() || schema == "{}" {
        return Ok(vec![]);
    }
    let map: serde_json::Map<String, Value> = serde_json::from_str(schema)
        .map_err(|e| AppError::BadRequest(format!("invalid schema JSON: {e}")))?;
    let mut out = Vec::new();
    for (key, spec) in &map {
        let legacy_optional = key.ends_with('?');
        let name = key.strip_suffix('?').unwrap_or(key).to_string();
        if name.is_empty() {
            return Err(AppError::BadRequest("schema field name is empty".into()));
        }
        let mut field = match spec {
            Value::String(ty) => SchemaField {
                name: name.clone(),
                type_name: ty.clone(),
                required: !legacy_optional,
                unique: false,
                index: false,
                default: None,
                relation: None,
                read_rule: String::new(),
                write_rule: String::new(),
            },
            Value::Object(obj) => SchemaField {
                name: name.clone(),
                type_name: string_meta(obj, "type"),
                required: obj
                    .get("required")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                unique: bool_meta(obj, "unique"),
                index: bool_meta(obj, "index"),
                default: obj.get("default").cloned(),
                relation: obj.get("relation").and_then(|v| {
                    v.as_str().map(str::to_string).or_else(|| {
                        v.get("collection")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    })
                }),
                read_rule: string_meta(obj, "read_rule"),
                write_rule: string_meta(obj, "write_rule"),
            },
            _ => {
                return Err(AppError::BadRequest(format!(
                    "schema field '{key}' must be a type string or metadata object"
                )));
            }
        };
        if field.type_name.is_empty() {
            field.type_name = "string".into();
        }
        if !SCHEMA_TYPES.contains(&field.type_name.as_str()) {
            return Err(AppError::BadRequest(format!(
                "schema field '{key}' has unknown type '{}' (expected one of: {})",
                field.type_name,
                SCHEMA_TYPES.join(", ")
            )));
        }
        if field.type_name == "relation" && field.relation.as_deref().unwrap_or("").is_empty() {
            return Err(AppError::BadRequest(format!(
                "schema relation field '{key}' must declare a target collection"
            )));
        }
        for (kind, rule) in [("read", &field.read_rule), ("write", &field.write_rule)] {
            if !rule.trim().is_empty()
                && let Err(e) = crate::filter::compile(rule)
            {
                return Err(AppError::BadRequest(format!(
                    "schema field '{key}' has invalid {kind}_rule: {e}"
                )));
            }
        }
        out.push(field);
    }
    Ok(out)
}

/// Validates a collection `schema` string.
pub fn validate_schema(schema: &str) -> Result<()> {
    parse_schema_fields(schema).map(|_| ())
}

/// Applies top-level defaults for fields missing from `data` in place.
pub fn apply_schema_defaults(data: &mut Value, schema: &str) {
    let Ok(fields) = parse_schema_fields(schema) else {
        return;
    };
    let Some(obj) = data.as_object_mut() else {
        return;
    };
    for field in fields {
        if let Some(default) = field.default
            && !obj.contains_key(&field.name)
        {
            obj.insert(field.name, default);
        }
    }
}

/// Every stored record document must be a JSON object, including schemaless
/// collections. Scalar documents would break field access, patching, expansion
/// and response masking invariants across the API surface.
pub fn validate_record_document(data: &Value) -> Result<()> {
    if data.is_object() {
        Ok(())
    } else {
        Err(AppError::BadRequest(
            "record data must be a JSON object".into(),
        ))
    }
}

pub fn validate_data(data: &Value, schema: &str) -> Result<()> {
    validate_record_document(data)?;
    if schema.is_empty() || schema == "{}" {
        return Ok(());
    }
    let fields = parse_schema_fields(schema)?;
    let mut errors = Vec::new();
    for field in fields {
        match data.get(&field.name) {
            None => {
                if field.required {
                    errors.push(format!("field '{}' is required", field.name));
                }
            }
            Some(v) if v.is_null() => {
                if field.required {
                    errors.push(format!("field '{}' must not be null", field.name));
                }
            }
            Some(v) => {
                if let Some(err) = validate_field(v, &field.type_name, &field.name) {
                    errors.push(err);
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(AppError::BadRequest(errors.join("; ")))
    }
}

fn sql_scalar(value: &Value) -> Option<Box<dyn rusqlite::types::ToSql>> {
    match value {
        Value::String(s) => Some(Box::new(s.clone())),
        Value::Bool(b) => Some(Box::new(*b as i64)),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(Box::new(i))
            } else {
                n.as_f64()
                    .map(|f| Box::new(f) as Box<dyn rusqlite::types::ToSql>)
            }
        }
        _ => None,
    }
}

/// Validates relation targets and unique fields against the database. These
/// constraints live in the storage layer so REST, batch, import and MCP writes
/// all enforce the same rules.
pub fn validate_record_constraints(
    conn: &rusqlite::Connection,
    collection: &str,
    schema: &str,
    data: &Value,
    exclude_id: Option<&str>,
) -> Result<()> {
    let fields = parse_schema_fields(schema)?;
    for field in &fields {
        let Some(value) = data.get(&field.name).filter(|v| !v.is_null()) else {
            continue;
        };
        if field.type_name == "relation" {
            let target_collection = field.relation.as_deref().unwrap_or("");
            let target_id = value.as_str().unwrap_or("");
            if target_id.is_empty() {
                return Err(AppError::BadRequest(format!(
                    "relation field '{}' must contain a record id",
                    field.name
                )));
            }
            if super::collections::get_collection(conn, target_collection)?.is_none() {
                return Err(AppError::BadRequest(format!(
                    "relation field '{}' targets unknown collection '{}'",
                    field.name, target_collection
                )));
            }
            if super::records::get_record(conn, target_collection, target_id)?.is_none() {
                return Err(AppError::BadRequest(format!(
                    "relation field '{}' references missing record '{}:{}'",
                    field.name, target_collection, target_id
                )));
            }
        }
        if field.unique
            && let Some(binding) = sql_scalar(value)
        {
            let sql = format!(
                "SELECT id FROM {} WHERE {} = ?1 LIMIT 2",
                super::schema::data_table_ident(collection),
                super::schema::field_ident(&field.name)
            );
            let mut stmt = conn
                .prepare(&sql)
                .map_err(|e| AppError::Internal(format!("prepare unique check: {e}")))?;
            let rows = stmt
                .query_map([binding.as_ref()], |row| row.get::<_, String>(0))
                .map_err(|e| AppError::Internal(format!("unique check: {e}")))?;
            for row in rows {
                let id = row.map_err(|e| AppError::Internal(e.to_string()))?;
                if Some(id.as_str()) != exclude_id {
                    return Err(AppError::Conflict(format!(
                        "field '{}' must be unique",
                        field.name
                    )));
                }
            }
        }
    }
    Ok(())
}
