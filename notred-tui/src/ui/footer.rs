use notred_tui_ui::atoms::hint;
use ratatui::Frame;
use ratatui::layout::Rect;

pub fn draw(frame: &mut Frame, area: Rect) {
    let help = " ↑/↓ move  Enter open/activate  Esc/← back  → actions  d remove  q quit ";
    frame.render_widget(hint(help), area);
}
