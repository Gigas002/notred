//! The box at the top: the count in its title, the status inside, all in the frame's color.

use notred_tui_ui::molecules::panel::panel;
use notred_tui_ui::tokens::{Role, style};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::screens::history::view_model::HeaderVm;

#[cfg(test)]
mod tests;

/// Draws `vm` in `area`.
pub fn render(f: &mut Frame, area: Rect, vm: &HeaderVm) {
    let block = panel(vm.title.clone()).style(style(Role::Frame));
    f.render_widget(
        Paragraph::new(Line::from(vm.status.clone())).block(block),
        area,
    );
}
