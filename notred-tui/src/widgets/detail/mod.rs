//! The selected row's detail, in a box titled ` Detail `.

use notred_tui_ui::molecules::panel::panel;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::Paragraph;

#[cfg(test)]
mod tests;

/// Draws `text` in `area`.
pub fn render(f: &mut Frame, area: Rect, text: &str) {
    f.render_widget(
        Paragraph::new(text.to_owned()).block(panel(" Detail ")),
        area,
    );
}
