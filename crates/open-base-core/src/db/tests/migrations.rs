use crate::db::*;
use rusqlite::Connection;

fn collection(name: &str, schema: &str) -> crate::models::Collection {
    crate::models::Collection {
        name: name.into(),
        schema: schema.into(),
        list_rule: String::new(),
        view_rule: String::new(),
        create_rule: String::new(),
        update_rule: String::new(),
        delete_rule: String::new(),
        r#type: "records".into(),
        created_at: String::new(),
        updated_at: String::new(),
    }
}

fn record(id: &str, data: serde_json::Value) -> crate::models::Record {
    crate::models::Record {
        id: id.into(),
        data,
        created_at: String::new(),
        updated_at: String::new(),
    }
}

#[test]
fn test_migration_apply_schema_seed_and_repeat() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_db(&conn).unwrap();

    let mut file = crate::models::MigrationFile {
        version: 1,
        name: "init".into(),
        collections: vec![collection("posts", r#"{"title":"string"}"#)],
        records: [(
            "posts".to_string(),
            vec![record("p1", serde_json::json!({"title":"hello"}))],
        )]
        .into_iter()
        .collect(),
        created_at: String::new(),
    };
    let summary = apply_migration(&conn, &file).unwrap();
    assert_eq!(summary.collections_created, 1);
    assert_eq!(summary.seed_records, 1);
    assert!(get_record(&conn, "posts", "p1").unwrap().is_some());

    let repeat = apply_migration(&conn, &file).unwrap();
    assert!(repeat.already_applied);
    assert_eq!(repeat.seed_records, 0);

    file.name = "add_slug".into();
    file.collections = vec![collection(
        "posts",
        r#"{"title":"string","slug?":{"type":"string","index":true}}"#,
    )];
    let summary = apply_migration(&conn, &file).unwrap();
    assert_eq!(summary.collections_updated, 1);
    assert_eq!(summary.seed_records, 0);
    let migrated = get_collection(&conn, "posts").unwrap().unwrap();
    assert!(migrated.schema.contains("slug"));

    let history = list_migrations(&conn).unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].name, "add_slug");
}
