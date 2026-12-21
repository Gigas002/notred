use ratatui::style::Color;
use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn the_hints_are_dim() {
    let mut terminal = Terminal::new(TestBackend::new(80, 1)).unwrap();
    terminal.draw(|f| render(f, f.area())).unwrap();
    let buffer = terminal.backend().buffer();
    let row: String = (0..80).map(|x| buffer[(x, 0)].symbol()).collect();
    assert!(row.starts_with(HINTS.trim_end()), "{row}");
    assert_eq!(buffer[(1, 0)].fg, Color::DarkGray);
}
