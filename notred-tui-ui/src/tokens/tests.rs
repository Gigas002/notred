use ratatui::style::{Color, Modifier};

use super::*;

#[test]
fn each_role_has_its_style() {
    assert_eq!(style(Role::Frame).fg, Some(Color::Cyan));
    assert_eq!(style(Role::Hint).fg, Some(Color::DarkGray));
    assert!(
        style(Role::Selected)
            .add_modifier
            .contains(Modifier::REVERSED)
    );
    assert!(style(Role::Heading).add_modifier.contains(Modifier::BOLD));
}
