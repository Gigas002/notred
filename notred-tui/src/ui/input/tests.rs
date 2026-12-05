use ratatui::crossterm::event::{
    Event, KeyCode as TermKeyCode, KeyEvent, KeyEventKind, KeyModifiers,
};

use super::*;

fn press(code: TermKeyCode, modifiers: KeyModifiers) -> Option<Key> {
    to_key(KeyEvent::new(code, modifiers))
}

#[test]
fn presses_keep_their_code_and_control() {
    let key = |code, ctrl| Some(Key { code, ctrl });
    assert_eq!(
        press(TermKeyCode::Char('r'), KeyModifiers::CONTROL),
        key(KeyCode::Char('r'), true)
    );
    assert_eq!(
        press(TermKeyCode::Char('j'), KeyModifiers::SHIFT),
        key(KeyCode::Char('j'), false)
    );
    for (term, ours) in [
        (TermKeyCode::Up, KeyCode::Up),
        (TermKeyCode::Down, KeyCode::Down),
        (TermKeyCode::Left, KeyCode::Left),
        (TermKeyCode::Right, KeyCode::Right),
        (TermKeyCode::Enter, KeyCode::Enter),
        (TermKeyCode::Esc, KeyCode::Esc),
        (TermKeyCode::Delete, KeyCode::Delete),
        (TermKeyCode::F(1), KeyCode::Other),
    ] {
        assert_eq!(press(term, KeyModifiers::NONE), key(ours, false));
    }
}

#[test]
fn releases_and_repeats_are_not_keys() {
    for kind in [KeyEventKind::Release, KeyEventKind::Repeat] {
        let event = KeyEvent::new_with_kind(TermKeyCode::Char('q'), KeyModifiers::NONE, kind);
        assert_eq!(to_key(event), None);
        assert_eq!(to_input(Event::Key(event)), Input::Other);
    }
    assert_eq!(to_input(Event::Resize(80, 24)), Input::Other);
}
