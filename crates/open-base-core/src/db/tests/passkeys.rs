use crate::db::*;
use rusqlite::Connection;

#[test]
fn test_passkey_challenge_is_single_use() {
    let conn = Connection::open_in_memory().unwrap();
    migrate_db(&conn).unwrap();
    store_passkey_challenge(&conn, "c1", "u1", "login", "{\"state\":true}").unwrap();

    let first = take_passkey_challenge(&conn, "c1", "login").unwrap();
    assert_eq!(first, Some(("u1".into(), "{\"state\":true}".into())));
    assert_eq!(take_passkey_challenge(&conn, "c1", "login").unwrap(), None);
}
