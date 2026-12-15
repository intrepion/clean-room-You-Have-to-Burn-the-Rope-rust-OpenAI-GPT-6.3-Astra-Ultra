use bellwake_server::load_server_id;

#[test]
fn identity_follows_the_database_across_restarts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("first.sqlite");
    let first = load_server_id(&path).unwrap();
    assert!(!first.is_empty());
    assert_eq!(load_server_id(&path).unwrap(), first);
    assert_ne!(
        load_server_id(dir.path().join("other.sqlite")).unwrap(),
        first
    );
}
