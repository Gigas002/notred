//! A row's actions, the chosen one reversed.

use notred_tui_ui::molecules::list;
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::screens::history::view_model::LineVm;

#[cfg(test)]
mod tests;

/// Draws `lines` in `area` under `title`.
pub fn render(f: &mut Frame, area: Rect, title: &str, lines: &[LineVm]) {
    let items = lines
        .iter()
        .map(|l| list::row(l.text.clone(), l.selected))
        .collect();
    list::render(f, area, title.to_owned(), items);
}
