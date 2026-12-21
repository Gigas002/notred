//! The history: a bold column heading, then a line per row, the selected one reversed.

use notred_tui_ui::molecules::list;
use notred_tui_ui::tokens::{Role, style};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::ListItem;

use crate::screens::history::view_model::LineVm;

#[cfg(test)]
mod tests;

/// Draws `lines` in `area`, titled ` History `.
pub fn render(f: &mut Frame, area: Rect, lines: &[LineVm]) {
    let heading = style(Role::Heading);
    let header = ListItem::new(Line::from(vec![
        Span::styled("     ID  ", heading),
        Span::styled("APP             ", heading),
        Span::styled("STATE   ", heading),
        Span::styled("SUMMARY", heading),
    ]));
    let mut items = vec![header];
    items.extend(lines.iter().map(|l| list::row(l.text.clone(), l.selected)));
    list::render(f, area, " History ".into(), items);
}
