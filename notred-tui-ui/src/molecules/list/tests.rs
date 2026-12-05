use ratatui::style::Modifier;
use ratatui::{Terminal, backend::TestBackend};

use super::*;

#[test]
fn the_selected_row_is_reversed() {
    let mut terminal = Terminal::new(TestBackend::new(10, 4)).unwrap();
    terminal
        .draw(|f| {
            let rows = vec![row("one", false), row("two", true)];
            render(f, f.area(), " L ".into(), rows);
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(1, 1)].symbol(), "o");
    assert!(!buffer[(1, 1)].modifier.contains(Modifier::REVERSED));
    assert_eq!(buffer[(1, 2)].symbol(), "t");
    assert!(buffer[(1, 2)].modifier.contains(Modifier::REVERSED));
}
