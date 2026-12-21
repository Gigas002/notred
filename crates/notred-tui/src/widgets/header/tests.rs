use ratatui::style::Color;
use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn the_header_frames_the_status_in_the_frame_s_color() {
    let vm = HeaderVm {
        title: " T ".into(),
        status: " ok ".into(),
    };
    let mut terminal = Terminal::new(TestBackend::new(10, 3)).unwrap();
    terminal.draw(|f| render(f, f.area(), &vm)).unwrap();
    let buffer = terminal.backend().buffer();
    let row = |y: u16| -> String { (0..10).map(|x| buffer[(x, y)].symbol()).collect() };
    assert_eq!(row(0), "┌ T ─────┐");
    assert_eq!(row(1), "│ ok     │");
    assert_eq!(buffer[(2, 1)].fg, Color::Cyan);
    assert_eq!(buffer[(0, 0)].fg, Color::Cyan);
}
