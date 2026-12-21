use ratatui::style::Modifier;
use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn the_actions_sit_under_their_title() {
    let lines = [LineVm {
        text: "▸ reply".into(),
        selected: true,
    }];
    let mut terminal = Terminal::new(TestBackend::new(20, 3)).unwrap();
    terminal
        .draw(|f| render(f, f.area(), " A ", &lines))
        .unwrap();
    let buffer = terminal.backend().buffer();
    let row = |y: u16| -> String { (0..20).map(|x| buffer[(x, y)].symbol()).collect() };
    assert_eq!(row(0), "┌ A ───────────────┐");
    assert_eq!(row(1), "│▸ reply           │");
    assert!(buffer[(3, 1)].modifier.contains(Modifier::REVERSED));
}
