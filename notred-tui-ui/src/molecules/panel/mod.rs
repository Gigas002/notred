//! A bordered box with a title.

use ratatui::widgets::{Block, Borders};

#[cfg(test)]
mod tests;

/// A box around its content, `title` on its top border.
pub fn panel<'a>(title: impl Into<ratatui::text::Line<'a>>) -> Block<'a> {
    Block::default().borders(Borders::ALL).title(title)
}
