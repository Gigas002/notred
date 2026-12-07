use std::path::{Path, PathBuf};

use super::resolve;
use crate::cli::Command;

#[test]
fn resolve_default_socket_under_runtime_dir() {
    let settings = resolve(None, Some(PathBuf::from("/tmp")), Command::Ping).unwrap();
    assert_eq!(settings.socket_path, Path::new("/tmp/notred.sock"));
}

#[test]
fn resolve_honors_socket_override() {
    let settings = resolve(Some("/run/notred.sock".into()), None, Command::Ping).unwrap();
    assert_eq!(settings.socket_path.to_str().unwrap(), "/run/notred.sock");
}

#[test]
fn no_socket_and_no_runtime_dir_is_unreachable() {
    let err = resolve(None, None, Command::Ping).unwrap_err();
    // It read "cannot reach notred daemon at XDG_RUNTIME_DIR not set": not a place.
    assert_eq!(
        err.to_string(),
        "cannot find notred's socket: XDG_RUNTIME_DIR is not set (pass --socket)"
    );
}
