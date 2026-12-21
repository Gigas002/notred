//! A list of rows in a titled panel, the selected one reversed.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::{List, ListItem};

use crate::molecules::panel::panel;
use crate::tokens::{Role, style};

#[cfg(test)]
mod tests;

/// A row: its content, and whether it is the selected one.
pub fn row<'a>(content: impl Into<ListItem<'a>>, selected: bool) -> ListItem<'a> {
    let item = content.into();
    if selected {
        item.style(style(Role::Selected))
    } else {
        item
    }
}

/// Draws `rows` in `area`, in a panel titled `title`.
pub fn render(f: &mut Frame, area: Rect, title: String, rows: Vec<ListItem>) {
    f.render_widget(List::new(rows).block(panel(title)), area);
}
