//! `notredctl` as the History port, against a stand-in script.
// A stand-in `notredctl`: logs its arguments, and answers `list-history`
// with two rows (`subscribe` prints one update and ends).
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::screens::history::{HistoryScreen, KeyOp, View};
use notred_app::ctl::{Ctl, SubscribeEvent};

const ROWS: &str = r#"[
  {"id": 2, "app_id": "chat", "summary": "two", "body": "", "urgency": "normal",
   "timeout_ms": 0, "has_actions": true, "action_keys": ["reply"], "received_at": 2,
   "state": "active"},
  {"id": 1, "app_id": "mail", "summary": "one", "body": "", "urgency": "low",
   "timeout_ms": 0, "has_actions": false, "action_keys": [], "received_at": 1,
   "state": "closed"}
]"#;

fn fake_ctl(dir: &Path, fail: &str) -> PathBuf {
    let log = dir.join("calls.log");
    let script = dir.join("notredctl");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\necho \"$*\" >> '{log}'\ncase \"$*\" in\n  *{fail}*) echo \"error: nope ($*)\" >&2; exit 1 ;;\n  *list-history*) cat <<'JSON'\n{ROWS}\nJSON\n;;\n  *subscribe*) echo '{{\"v\":1,\"type\":\"event\",\"event\":{{\"kind\":\"update\",\"items\":[]}}}}' ;;\nesac\n",
            log = log.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    script
}

/// Writing a script while another test forks can leave it open for
/// writing in that child, and exec then fails with ETXTBSY: these tests
/// take turns.
static SPAWN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn turn() -> std::sync::MutexGuard<'static, ()> {
    SPAWN_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn calls(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("calls.log")).unwrap_or_default()
}

#[test]
fn refresh_activate_and_remove_call_notredctl() {
    let _turn = turn();
    let dir = tempfile::tempdir().unwrap();
    let ctl = Ctl::new(fake_ctl(dir.path(), "NEVER"), Some("/s.sock".into()));
    ctl.ping().unwrap();
    let mut ctl = ctl;
    let mut app = HistoryScreen::new();
    app.refresh(&mut ctl);
    assert_eq!(app.rows.len(), 2);

    // Row 2 has actions: Enter opens them, Enter again runs the first.
    app.op(KeyOp::Enter, &mut ctl);
    assert!(matches!(app.view, View::Actions { row_id: 2, .. }));
    app.op(KeyOp::Enter, &mut ctl);
    assert_eq!(app.status, "activated 2");
    assert_eq!(app.view, View::List);

    app.op(KeyOp::Down, &mut ctl);
    app.op(KeyOp::Remove, &mut ctl);
    assert_eq!(app.status, "removed 1");

    let log = calls(dir.path());
    assert!(log.contains("--socket /s.sock activate 2 reply"), "{log}");
    assert!(log.contains("--socket /s.sock remove 1"), "{log}");
}

#[test]
fn errors_show_in_the_status_line() {
    let _turn = turn();
    let dir = tempfile::tempdir().unwrap();
    let mut ctl = Ctl::new(fake_ctl(dir.path(), "remove"), None);
    let mut app = HistoryScreen::new();
    app.refresh(&mut ctl);
    app.op(KeyOp::Remove, &mut ctl);
    assert!(app.status.contains("nope"), "{}", app.status);
}

#[test]
fn a_missing_notredctl_is_reported() {
    let ctl = Ctl::new("/nonexistent/notredctl", None);
    assert!(ctl.ping().unwrap_err().to_string().contains("not found"));
}

#[test]
fn subscribe_forwards_a_refresh_then_the_end() {
    let _turn = turn();
    let dir = tempfile::tempdir().unwrap();
    let ctl = Ctl::new(fake_ctl(dir.path(), "NEVER"), None);
    let (tx, rx) = std::sync::mpsc::channel();
    ctl.spawn_subscribe(tx).unwrap().join().unwrap();
    assert_eq!(rx.recv().unwrap(), SubscribeEvent::Refresh);
    assert!(matches!(
        rx.recv().unwrap(),
        SubscribeEvent::Disconnected(_)
    ));
    let mut ctl = Ctl::new(fake_ctl(dir.path(), "NEVER"), None);
    let mut app = HistoryScreen::new();
    app.news(SubscribeEvent::Refresh, &mut ctl);
    assert_eq!(app.rows.len(), 2);
    app.news(SubscribeEvent::Disconnected("gone".into()), &mut ctl);
    assert!(app.status.contains("gone"));
}
