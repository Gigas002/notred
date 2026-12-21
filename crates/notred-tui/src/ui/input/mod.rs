//! The terminal's input: [`spawn_reader`] reads it on a thread of its own and sends each
//! key press as notred-tui's own [`Key`]; anything else (a release, a resize) is
//! [`Input::Other`], and a failed read [`Input::Failed`].

use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use ratatui::crossterm::event::{
    self, Event, KeyCode as TermKeyCode, KeyEvent, KeyEventKind, KeyModifiers,
};

#[cfg(test)]
mod tests;

/// The keys notred-tui reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCode {
    /// A character.
    Char(char),
    /// Up arrow.
    Up,
    /// Down arrow.
    Down,
    /// Left arrow.
    Left,
    /// Right arrow.
    Right,
    /// Enter.
    Enter,
    /// Escape.
    Esc,
    /// Delete.
    Delete,
    /// Any other key.
    Other,
}

/// A key, and whether Control was held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    /// Which key.
    pub code: KeyCode,
    /// Whether Control was held.
    pub ctrl: bool,
}

/// What the terminal reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    /// A key press.
    Key(Key),
    /// Anything else: a release, a repeat, a resize, the mouse.
    Other,
    /// Reading the terminal failed; the loop stops with this error.
    Failed(String),
}

/// crossterm's key as notred-tui's, for a press; `None` for a release or a repeat.
pub fn to_key(key: KeyEvent) -> Option<Key> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    let code = match key.code {
        TermKeyCode::Char(c) => KeyCode::Char(c),
        TermKeyCode::Up => KeyCode::Up,
        TermKeyCode::Down => KeyCode::Down,
        TermKeyCode::Left => KeyCode::Left,
        TermKeyCode::Right => KeyCode::Right,
        TermKeyCode::Enter => KeyCode::Enter,
        TermKeyCode::Esc => KeyCode::Esc,
        TermKeyCode::Delete => KeyCode::Delete,
        _ => KeyCode::Other,
    };
    Some(Key {
        code,
        ctrl: key.modifiers.contains(KeyModifiers::CONTROL),
    })
}

/// crossterm's event as notred-tui's input.
pub fn to_input(event: Event) -> Input {
    match event {
        Event::Key(key) => to_key(key).map_or(Input::Other, Input::Key),
        _ => Input::Other,
    }
}

/// Reads the terminal on a thread until `tx` closes or a read fails.
pub fn spawn_reader(tx: Sender<Input>) {
    thread::spawn(move || {
        loop {
            let input = match event::poll(Duration::from_millis(100)) {
                Ok(false) => continue,
                Ok(true) => match event::read() {
                    Ok(event) => to_input(event),
                    Err(e) => Input::Failed(e.to_string()),
                },
                Err(e) => Input::Failed(e.to_string()),
            };
            let failed = matches!(input, Input::Failed(_));
            if tx.send(input).is_err() || failed {
                break;
            }
        }
    });
}
