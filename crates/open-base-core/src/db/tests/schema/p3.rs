use super::*;

#[test]
fn test_rich_schema_defaults_unique_relations_and_indexes() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_db(&conn).unwrap();

    insert_collection(&conn, "users", r#"{"name":"string"}"#).unwrap();
    create_collection_table(&conn, "users", r#"{"name":"string"}"#).unwrap();
    insert_record(&conn, "users", "u1", &serde_json::json!({"name":"Ada"})).unwrap();

    let schema = r#"{
        "slug": {"type":"string","required":true,"unique":true,"index":true},
        "status": {"type":"string","default":"draft"},
        "views": {"type":"integer","index":true,"default":0},
        "author": {"type":"relation","relation":"users","required":true}
    }"#;
    insert_collection(&conn, "posts", schema).unwrap();
    create_collection_table(&conn, "posts", schema).unwrap();

    // Defaults are materialized before validation and returned in the record.
    let rec = insert_record(
        &conn,
        "posts",
        "p1",
        &serde_json::json!({"slug":"one","author":"u1"}),
    )
    .unwrap();
    assert_eq!(rec.data["status"], "draft");

    // Unique conflicts and missing relation targets are rejected.
    let err = insert_record(
        &conn,
        "posts",
        "p2",
        &serde_json::json!({"slug":"one","author":"u1"}),
    )
    .unwrap_err();
    assert!(matches!(err, AppError::Conflict(_)));
    let err = insert_record(
        &conn,
        "posts",
        "p3",
        &serde_json::json!({"slug":"three","author":"missing"}),
    )
    .unwrap_err();
    assert!(matches!(err, AppError::BadRequest(_)));

    // Updating the same record without changing its unique value is allowed.
    update_record(
        &conn,
        "posts",
        "p1",
        &serde_json::json!({"slug":"one","author":"u1","status":"live"}),
    )
    .unwrap();

    // Schema metadata generated both the unique and non-unique SQLite indexes.
    let index_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND tbl_name='_data_posts' AND name LIKE 'idx_posts_%'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(index_count, 2);
}

#[test]
fn test_relation_schema_requires_target_collection_metadata() {
    let err = validate_schema(r#"{"author":{"type":"relation"}}"#).unwrap_err();
    assert!(matches!(err, AppError::BadRequest(_)));
}

#[test]
fn test_schema_identifiers_and_json_paths_are_safely_quoted() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_db(&conn).unwrap();
    let collection = "odd \"collection\"";
    let quoted_field = "odd \"field\"";
    let schema = serde_json::json!({
        quoted_field: "string",
        "dotted.key": "string"
    })
    .to_string();

    insert_collection(&conn, collection, &schema).unwrap();
    create_collection_table(&conn, collection, &schema).unwrap();
    insert_record(
        &conn,
        collection,
        "r1",
        &serde_json::json!({
            quoted_field: "value",
            "dotted.key": "dot-value"
        }),
    )
    .unwrap();

    let table = format!("\"{}\"", format!("_data_{collection}").replace('"', "\"\""));
    let field = format!("\"{}\"", quoted_field.replace('"', "\"\""));
    let value: String = conn
        .query_row(
            &format!("SELECT {field} FROM {table} WHERE id = 'r1'"),
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(value, "value");

    let dotted: String = conn
        .query_row(
            &format!("SELECT \"dotted.key\" FROM {table} WHERE id = 'r1'"),
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(dotted, "dot-value");
}
