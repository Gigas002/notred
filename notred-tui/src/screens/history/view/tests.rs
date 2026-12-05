use crate::screens::history::{HistoryScreen, KeyOp};
use crate::testing::{FakeHistory, row, text};

#[test]
fn the_list_shows_rows_and_the_selected_detail() {
    let mut screen = HistoryScreen::new();
    screen.rows = vec![row(7, "Inbox: 3 new", &[]), row(8, "Second", &[])];
    screen.status = "removed 9".into();
    let text = text(&screen, 80, 24);
    for needle in [
        "Inbox: 3 new",
        "Second",
        "mail",
        "the body text",
        "removed 9",
        "↑/↓ move",
    ] {
        assert!(text.contains(needle), "no {needle:?} in\n{text}");
    }
}

#[test]
fn the_actions_view_lists_the_keys() {
    let mut screen = HistoryScreen::new();
    screen.rows = vec![row(7, "Chat", &["reply", "mute"])];
    screen.op(KeyOp::Enter, &mut FakeHistory::default());
    let text = text(&screen, 80, 24);
    for needle in ["reply", "mute", "Chat"] {
        assert!(text.contains(needle), "no {needle:?} in\n{text}");
    }
}

#[test]
fn drawing_never_panics_at_any_size() {
    let mut screen = HistoryScreen::new();
    screen.rows = vec![row(7, "Chat", &["reply"])];
    for (w, h) in [(1, 1), (3, 2), (20, 5), (80, 24)] {
        text(&screen, w, h);
    }
    assert!(!text(&HistoryScreen::new(), 80, 24).trim().is_empty());
}
