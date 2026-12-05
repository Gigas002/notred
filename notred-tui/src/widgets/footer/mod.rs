//! The key hints at the bottom.

use notred_tui_ui::atoms::hint;
use ratatui::Frame;
use ratatui::layout::Rect;

#[cfg(test)]
mod tests;

/// The hints.
pub const HINTS: &str = " ↑/↓ move  Enter open/activate  Esc/← back  → actions  d remove  q quit ";

/// Draws the hints in `area`.
pub fn render(f: &mut Frame, area: Rect) {
    f.render_widget(hint(HINTS), area);
}
