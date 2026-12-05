//! The smallest pieces: a label cut to a width, the marker of the selected row, a hint line.

use ratatui::widgets::Paragraph;

use crate::tokens::{Role, style};

#[cfg(test)]
mod tests;

/// `s` cut to `max` characters, the last one `…` when cut.
pub fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!(
            "{}…",
            s.chars().take(max.saturating_sub(1)).collect::<String>()
        )
    }
}

/// `▸` before the selected row, a space before the others.
pub fn marker(selected: bool) -> &'static str {
    if selected { "▸" } else { " " }
}

/// `text` dim, for key hints.
pub fn hint(text: &str) -> Paragraph<'_> {
    Paragraph::new(text).style(style(Role::Hint))
}
