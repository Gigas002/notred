use ratatui::style::Modifier;
use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn a_bold_heading_then_the_lines_the_selected_one_reversed() {
    let lines = [
        LineVm {
            text: "  one".into(),
            selected: false,
        },
        LineVm {
            text: "▸ two".into(),
            selected: true,
        },
    ];
    let mut terminal = Terminal::new(TestBackend::new(40, 5)).unwrap();
    terminal.draw(|f| render(f, f.area(), &lines)).unwrap();
    let buffer = terminal.backend().buffer();
    let row = |y: u16| -> String { (0..40).map(|x| buffer[(x, y)].symbol()).collect() };
    assert!(row(0).starts_with("┌ History "), "{}", row(0));
    assert!(row(1).starts_with("│     ID  APP"), "{}", row(1));
    assert!(buffer[(6, 1)].modifier.contains(Modifier::BOLD));
    assert!(row(2).starts_with("│  one"), "{}", row(2));
    assert!(!buffer[(3, 2)].modifier.contains(Modifier::REVERSED));
    assert!(row(3).starts_with("│▸ two"), "{}", row(3));
    assert!(buffer[(3, 3)].modifier.contains(Modifier::REVERSED));
}
