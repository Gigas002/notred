use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn the_detail_keeps_its_lines() {
    let mut terminal = Terminal::new(TestBackend::new(14, 4)).unwrap();
    terminal
        .draw(|f| render(f, f.area(), "#1  low  a\nbody"))
        .unwrap();
    let buffer = terminal.backend().buffer();
    let row = |y: u16| -> String { (0..14).map(|x| buffer[(x, y)].symbol()).collect() };
    assert_eq!(row(0), "┌ Detail ────┐");
    assert_eq!(row(1), "│#1  low  a  │");
    assert_eq!(row(2), "│body        │");
}
