use std::process::Command;

fn server() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bellwake-server"));
    // A malformed bind address also limits the impact of a validation regression.
    command
        .env("BELLWAKE_BIND", "invalid")
        .env_remove("BELLWAKE_ORIGIN");
    command
}

#[test]
fn invalid_origins_are_rejected_before_creating_the_database() {
    let dir = tempfile::tempdir().unwrap();
    for origin in [
        "ftp://example.com",
        "http://:4321",
        "https://example.com/play",
        "https://example.com/?query",
        "https://name@example.com",
        "https://example.com/#fragment",
        "https://example.com,https://other.example.com",
    ] {
        let output = server()
            .current_dir(dir.path())
            .env("BELLWAKE_ORIGIN", origin)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{origin}");
        assert!(
            !dir.path().join("bellwake.sqlite").exists(),
            "accepted {origin}"
        );
    }
}

#[test]
fn a_bind_failure_keeps_the_installation_id_for_the_next_startup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bellwake.sqlite");
    let output = server().current_dir(dir.path()).output().unwrap();
    assert!(!output.status.success());
    assert!(path.exists());
    let id = bellwake_server::load_server_id(&path).unwrap();
    for origin in ["https://example.com", "http://localhost:4321/"] {
        let output = server()
            .env("BELLWAKE_DB", &path)
            .env("BELLWAKE_ORIGIN", origin)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(!String::from_utf8_lossy(&output.stderr).contains("BELLWAKE_ORIGIN"));
        assert_eq!(bellwake_server::load_server_id(&path).unwrap(), id);
    }
}

#[cfg(unix)]
#[test]
fn non_unicode_origin_is_an_error() {
    use std::os::unix::ffi::OsStringExt;
    let dir = tempfile::tempdir().unwrap();
    let output = server()
        .current_dir(dir.path())
        .env("BELLWAKE_ORIGIN", std::ffi::OsString::from_vec(vec![0xff]))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!dir.path().join("bellwake.sqlite").exists());
}
