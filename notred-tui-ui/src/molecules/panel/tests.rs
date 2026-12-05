use ratatui::widgets::Paragraph;
use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn a_panel_frames_its_content_under_its_title() {
    let mut terminal = Terminal::new(TestBackend::new(12, 3)).unwrap();
    terminal
        .draw(|f| f.render_widget(Paragraph::new("hi").block(panel(" T ")), f.area()))
        .unwrap();
    let buffer = terminal.backend().buffer();
    let row = |y: u16| -> String { (0..12).map(|x| buffer[(x, y)].symbol()).collect() };
    assert_eq!(row(0), "┌ T ───────┐");
    assert_eq!(row(1), "│hi        │");
    assert_eq!(row(2), "└──────────┘");
}
