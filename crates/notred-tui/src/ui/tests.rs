use std::sync::mpsc;

use ratatui::backend::TestBackend;

use super::input::{Input, KeyCode};
use super::*;
use crate::testing::{FakeHistory, key, row};

fn terminal() -> Terminal<TestBackend> {
    Terminal::new(TestBackend::new(60, 16)).unwrap()
}

#[test]
fn keys_and_news_reach_the_screen_and_q_leaves() {
    let mut history = FakeHistory::new(vec![row(1, "one", &[]), row(2, "two", &[])]);
    let mut screen = HistoryScreen::new();
    let (input_tx, input_rx) = mpsc::channel();
    let (news_tx, news_rx) = mpsc::channel();
    news_tx.send(SubscribeEvent::Refresh).unwrap();
    for input in [
        Input::Other,
        Input::Key(key(KeyCode::Down)),
        Input::Key(key(KeyCode::Char('d'))),
        Input::Key(key(KeyCode::Char('q'))),
        Input::Key(key(KeyCode::Up)),
    ] {
        input_tx.send(input).unwrap();
    }
    let mut terminal = terminal();
    let ports = Ports {
        input: input_rx,
        news: news_rx,
        terminal: &mut terminal,
        history: &mut history,
    };
    run(&mut screen, ports).unwrap();

    assert!(screen.should_quit());
    assert_eq!(history.calls, ["list", "remove 2", "list"]);
    assert_eq!(screen.selected, 0, "the key after q was never read");
}

#[test]
fn the_loop_ends_with_its_input_and_fails_with_it() {
    let mut screen = HistoryScreen::new();
    let (input_tx, input_rx) = mpsc::channel::<Input>();
    let (_news_tx, news_rx) = mpsc::channel();
    drop(input_tx);
    let mut terminal = terminal();
    let ports = Ports {
        input: input_rx,
        news: news_rx,
        terminal: &mut terminal,
        history: &mut FakeHistory::default(),
    };
    run(&mut screen, ports).unwrap();

    let (input_tx, input_rx) = mpsc::channel();
    let (_news_tx, news_rx) = mpsc::channel();
    input_tx.send(Input::Failed("tty gone".into())).unwrap();
    let ports = Ports {
        input: input_rx,
        news: news_rx,
        terminal: &mut terminal,
        history: &mut FakeHistory::default(),
    };
    let err = run(&mut screen, ports).unwrap_err();
    assert_eq!(err.to_string(), "tty gone");
}
