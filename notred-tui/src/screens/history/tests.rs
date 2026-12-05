use notred_app::ctl::SubscribeEvent;

use super::*;
use crate::testing::{FakeHistory, key, row};
use crate::ui::input::{Key, KeyCode};

#[test]
fn keys_map_arrows_first_and_vim_keys_too() {
    let op = |code| key_op(key(code));
    for (code, expected) in [
        (KeyCode::Char('q'), KeyOp::Quit),
        (KeyCode::Down, KeyOp::Down),
        (KeyCode::Char('j'), KeyOp::Down),
        (KeyCode::Up, KeyOp::Up),
        (KeyCode::Char('k'), KeyOp::Up),
        (KeyCode::Left, KeyOp::Back),
        (KeyCode::Char('h'), KeyOp::Back),
        (KeyCode::Esc, KeyOp::Back),
        (KeyCode::Right, KeyOp::Forward),
        (KeyCode::Char('l'), KeyOp::Forward),
        (KeyCode::Enter, KeyOp::Enter),
        (KeyCode::Delete, KeyOp::Remove),
        (KeyCode::Char('d'), KeyOp::Remove),
        (KeyCode::Char('r'), KeyOp::None),
        (KeyCode::Other, KeyOp::None),
    ] {
        assert_eq!(op(code), expected, "{code:?}");
    }
    let ctrl_r = Key {
        code: KeyCode::Char('r'),
        ctrl: true,
    };
    assert_eq!(key_op(ctrl_r), KeyOp::Refresh);
}

#[test]
fn enter_opens_a_row_s_actions_and_back_returns() {
    let mut history = FakeHistory::default();
    let mut screen = HistoryScreen::new();
    screen.rows = vec![row(1, "one", &["yes", "no"])];
    screen.op(KeyOp::Enter, &mut history);
    assert_eq!(
        screen.view,
        View::Actions {
            row_id: 1,
            selected: 0
        }
    );
    screen.op(KeyOp::Back, &mut history);
    assert_eq!(screen.view, View::List);
    assert!(history.calls.is_empty());
}

#[test]
fn an_action_runs_and_closes_the_actions() {
    let mut history = FakeHistory::default();
    let mut screen = HistoryScreen::new();
    screen.rows = vec![row(1, "one", &["yes", "no"]), row(2, "two", &[])];
    screen.op(KeyOp::Forward, &mut history);
    screen.op(KeyOp::Down, &mut history);
    screen.op(KeyOp::Down, &mut history);
    screen.op(KeyOp::Enter, &mut history);
    assert_eq!(screen.status, "activated 1");
    assert_eq!(screen.view, View::List);

    screen.op(KeyOp::Down, &mut history);
    screen.op(KeyOp::Enter, &mut history);
    assert_eq!(history.calls, ["activate 1 no", "activate 2 -"]);
}

#[test]
fn removing_reads_the_rows_again_and_says_so() {
    let mut history = FakeHistory::new(vec![row(1, "one", &[]), row(2, "two", &[])]);
    let mut screen = HistoryScreen::new();
    screen.refresh(&mut history);
    screen.op(KeyOp::Down, &mut history);
    screen.op(KeyOp::Remove, &mut history);
    assert_eq!(history.calls, ["list", "remove 2", "list"]);
    assert_eq!(screen.rows.len(), 1);
    assert_eq!(screen.selected, 0, "the selection stays in range");
    assert_eq!(screen.status, "removed 2");
}

#[test]
fn failures_show_in_the_status() {
    let mut history = FakeHistory::new(vec![row(1, "one", &[])]);
    history.fail = Some("remove");
    let mut screen = HistoryScreen::new();
    screen.refresh(&mut history);
    screen.op(KeyOp::Remove, &mut history);
    assert_eq!(screen.status, "notredctl failed: nope");

    // A failed read shows notredctl's own message.
    history.fail = Some("list");
    screen.op(KeyOp::Refresh, &mut history);
    assert_eq!(screen.status, "nope");
    assert_eq!(screen.rows.len(), 1, "the rows stay");
}

#[test]
fn quitting_clears_the_status() {
    let mut history = FakeHistory::default();
    let mut screen = HistoryScreen::new();
    screen.status = "removed 1".into();
    screen.key(key(KeyCode::Char('q')), &mut history);
    assert!(screen.should_quit());
    assert_eq!(screen.status, "");
}

/// Regression: quitting was a status text, so a subscription ending in the same tick
/// overwrote it and `q` did nothing.
#[test]
fn the_subscription_ending_does_not_cancel_quitting() {
    let mut history = FakeHistory::default();
    let mut screen = HistoryScreen::new();
    screen.op(KeyOp::Quit, &mut history);
    screen.news(
        SubscribeEvent::Disconnected("subscribe stream ended".into()),
        &mut history,
    );
    assert!(screen.should_quit());
}

#[test]
fn news_of_a_change_reads_the_rows() {
    let mut history = FakeHistory::new(vec![row(1, "one", &[])]);
    let mut screen = HistoryScreen::new();
    screen.news(SubscribeEvent::Refresh, &mut history);
    assert_eq!(screen.rows.len(), 1);
    screen.news(SubscribeEvent::Disconnected("gone".into()), &mut history);
    assert_eq!(screen.status, "subscribe ended: gone");
}
