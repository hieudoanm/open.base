use crate::db::*;
use rusqlite::Connection;

fn setup() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    migrate_db(&conn).unwrap();
    insert_collection(&conn, "articles", "{}").unwrap();
    create_collection_table(&conn, "articles", "{}").unwrap();
    conn
}

#[test]
fn test_fts_search_insert_update_delete() {
    let conn = setup();
    insert_record(
        &conn,
        "articles",
        "a1",
        &serde_json::json!({"title":"Rust database guide","tags":["sqlite","search"]}),
    )
    .unwrap();
    insert_record(
        &conn,
        "articles",
        "a2",
        &serde_json::json!({"title":"Cooking pasta","body":"tomato basil"}),
    )
    .unwrap();

    let page = list_records(&conn, "articles", 1, 20, "database").unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.records[0].id, "a1");

    // Search reaches nested values and uses token-prefix semantics.
    let page = list_records(&conn, "articles", 1, 20, "sql").unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.records[0].id, "a1");

    update_record(
        &conn,
        "articles",
        "a1",
        &serde_json::json!({"title":"Now about gardening"}),
    )
    .unwrap();
    assert_eq!(
        list_records(&conn, "articles", 1, 20, "database")
            .unwrap()
            .total,
        0
    );
    assert_eq!(
        list_records(&conn, "articles", 1, 20, "garden")
            .unwrap()
            .total,
        1
    );

    delete_record(&conn, "articles", "a1").unwrap();
    assert_eq!(
        list_records(&conn, "articles", 1, 20, "garden")
            .unwrap()
            .total,
        0
    );
}

#[test]
fn test_fts_index_rebuilds_preexisting_rows() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_db(&conn).unwrap();
    insert_collection(&conn, "legacy", "{}").unwrap();
    conn.execute(
        "CREATE TABLE \"_data_legacy\" (id TEXT PRIMARY KEY, data TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO \"_data_legacy\" VALUES ('r1', '{\"title\":\"ancient document\"}', 'now', 'now')",
        [],
    )
    .unwrap();

    let page = list_records(&conn, "legacy", 1, 20, "ancient").unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.records[0].id, "r1");
}
