//! Smoke tests for the `notred` binary.

#[test]
fn help_exits_zero() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_notred"))
        .arg("--help")
        .output()
        .expect("notred binary");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("notred"));
}

/// `notred ping` prints "pong" on stdout; its log, an error here (no daemon), used to go
/// there too, so a script reading stdout read the log line as the answer.
#[test]
fn the_log_goes_to_stderr() {
    let dir = tempfile::tempdir().expect("a temp dir");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_notred"))
        .arg("ping")
        .env("XDG_RUNTIME_DIR", dir.path())
        .env("XDG_CONFIG_HOME", dir.path())
        .env("HOME", dir.path())
        .env("NO_COLOR", "1")
        .output()
        .expect("notred binary");
    assert!(!output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(String::from_utf8_lossy(&output.stderr).contains("daemon not reachable"));
}
