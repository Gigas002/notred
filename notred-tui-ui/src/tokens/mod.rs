//! The styles by role, in the terminal's own colors.

use ratatui::style::{Color, Modifier, Style};

#[cfg(test)]
mod tests;

/// What a piece of the screen is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The header's frame and text.
    Frame,
    /// Key hints.
    Hint,
    /// The selected row.
    Selected,
    /// A column heading.
    Heading,
}

/// The style of `role`.
pub fn style(role: Role) -> Style {
    match role {
        Role::Frame => Style::default().fg(Color::Cyan),
        Role::Hint => Style::default().fg(Color::DarkGray),
        Role::Selected => Style::default().add_modifier(Modifier::REVERSED),
        Role::Heading => Style::default().add_modifier(Modifier::BOLD),
    }
}
