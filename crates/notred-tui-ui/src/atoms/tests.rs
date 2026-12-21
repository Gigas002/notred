use ratatui::style::Color;
use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn truncate_short_unchanged() {
    assert_eq!(truncate("hi", 10), "hi");
    assert_eq!(truncate("exact", 5), "exact");
}

#[test]
fn truncate_long_adds_ellipsis() {
    assert_eq!(truncate("hello world", 8), "hello w…");
    assert_eq!(truncate("日本語のメッセージ", 4), "日本語…");
    assert_eq!(truncate("ab", 0), "…");
}

#[test]
fn the_marker_shows_the_selection() {
    assert_eq!(marker(true), "▸");
    assert_eq!(marker(false), " ");
}

#[test]
fn a_hint_is_dim() {
    let mut terminal = Terminal::new(TestBackend::new(6, 1)).unwrap();
    terminal
        .draw(|f| f.render_widget(hint("keys"), f.area()))
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(0, 0)].symbol(), "k");
    assert_eq!(buffer[(0, 0)].fg, Color::DarkGray);
}
