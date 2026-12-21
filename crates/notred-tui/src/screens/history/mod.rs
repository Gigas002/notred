//! The history screen: notred's history, or one notification's actions. This module is its
//! state and what keys and the subscription's news do to it; [`view_model`] turns it into
//! what is drawn and [`view`] draws it.
//!
//! ```text
//! ┌ notred-tui — 2 notification(s) ──────────────────────────────┐
//! │ connected via notredctl                                       │
//! └───────────────────────────────────────────────────────────────┘
//! ┌ History ──────────────────────────────────────────────────────┐
//! │     ID  APP             STATE   SUMMARY                       │
//! │▸    7  firefox           active    Download finished          │
//! └───────────────────────────────────────────────────────────────┘
//! ┌ Detail ───────────────────────────────────────────────────────┐
//! │#7  normal  firefox                                            │
//! └───────────────────────────────────────────────────────────────┘
//!  ↑/↓ move  Enter open/activate  Esc/← back  → actions  d remove  q quit
//! ```
//!
//! Keys that need notred (a refresh, a removal, an action) go through the [`History`] port
//! they're given, in the order the key needs them.

use notred_app::ctl::{CtlError, SubscribeEvent};
use notred_core::wire::HistoryRow;

use crate::ui::History;
use crate::ui::input::{Key, KeyCode};

pub mod view;
pub mod view_model;

#[cfg(test)]
mod tests;

/// What the screen shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum View {
    /// The history.
    #[default]
    List,
    /// The actions of row `row_id`, `selected` the chosen one.
    Actions {
        /// The notification.
        row_id: u32,
        /// The chosen action.
        selected: usize,
    },
}

/// What a key does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOp {
    /// Nothing.
    None,
    /// Leave (`q`).
    Quit,
    /// Read the history again (Ctrl+R).
    Refresh,
    /// Up (`k`, ↑).
    Up,
    /// Down (`j`, ↓).
    Down,
    /// Back to the list (`h`, ←, Esc).
    Back,
    /// Open the actions (`l`, →).
    Forward,
    /// Open the actions, or run the default or chosen one (Enter).
    Enter,
    /// Remove the selected row (`d`, Delete).
    Remove,
}

/// What `key` does: arrows first, vim's keys too.
pub fn key_op(key: Key) -> KeyOp {
    match key.code {
        KeyCode::Char('q') => KeyOp::Quit,
        KeyCode::Char('j') | KeyCode::Down => KeyOp::Down,
        KeyCode::Char('k') | KeyCode::Up => KeyOp::Up,
        KeyCode::Char('h') | KeyCode::Left | KeyCode::Esc => KeyOp::Back,
        KeyCode::Char('l') | KeyCode::Right => KeyOp::Forward,
        KeyCode::Enter => KeyOp::Enter,
        KeyCode::Delete | KeyCode::Char('d') => KeyOp::Remove,
        KeyCode::Char('r') if key.ctrl => KeyOp::Refresh,
        _ => KeyOp::None,
    }
}

/// The screen's state.
#[derive(Debug, Default)]
pub struct HistoryScreen {
    /// The history's rows, as last read.
    pub rows: Vec<HistoryRow>,
    /// The selected row.
    pub selected: usize,
    /// The list or a row's actions.
    pub view: View,
    /// What the last operation said, or why it failed.
    pub status: String,
    quit: bool,
}

impl HistoryScreen {
    /// An empty screen; [`HistoryScreen::refresh`] fills it.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the rows from `history`, keeping the selection in range; a failure becomes
    /// the status.
    pub fn refresh(&mut self, history: &mut impl History) {
        match history.list_history() {
            Ok(rows) => {
                self.rows = rows;
                if self.selected >= self.rows.len() {
                    self.selected = self.rows.len().saturating_sub(1);
                }
                self.status.clear();
            }
            Err(CtlError::Command(msg)) => self.status = msg,
            Err(e) => self.status = e.to_string(),
        }
    }

    /// What `key` does.
    pub fn key(&mut self, key: Key, history: &mut impl History) {
        self.op(key_op(key), history);
    }

    /// What `op` does.
    pub fn op(&mut self, op: KeyOp, history: &mut impl History) {
        match op {
            KeyOp::None => {}
            KeyOp::Quit => {
                self.status.clear();
                self.quit = true;
            }
            KeyOp::Refresh => self.refresh(history),
            KeyOp::Up => self.move_up(),
            KeyOp::Down => self.move_down(),
            KeyOp::Back => self.back(),
            KeyOp::Forward => self.forward(),
            KeyOp::Enter => self.enter(history),
            KeyOp::Remove => self.remove_selected(history),
        }
    }

    /// Takes in the subscription's news: a change reads the rows again, its end is shown.
    pub fn news(&mut self, event: SubscribeEvent, history: &mut impl History) {
        match event {
            SubscribeEvent::Refresh => self.refresh(history),
            SubscribeEvent::Disconnected(msg) => {
                self.status = format!("subscribe ended: {msg}");
            }
        }
    }

    fn move_up(&mut self) {
        match &mut self.view {
            View::List => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
            }
            View::Actions { selected, .. } => {
                if *selected > 0 {
                    *selected -= 1;
                }
            }
        }
    }

    fn move_down(&mut self) {
        match &mut self.view {
            View::List => {
                if self.selected + 1 < self.rows.len() {
                    self.selected += 1;
                }
            }
            View::Actions { row_id, selected } => {
                let len = keys_for_id(&self.rows, *row_id).len();
                if *selected + 1 < len {
                    *selected += 1;
                }
            }
        }
    }

    fn back(&mut self) {
        if matches!(self.view, View::Actions { .. }) {
            self.view = View::List;
        }
    }

    fn forward(&mut self) {
        let View::List = &self.view else {
            return;
        };
        let Some(row) = self.rows.get(self.selected) else {
            return;
        };
        if row.has_actions && !row.action_keys.is_empty() {
            self.view = View::Actions {
                row_id: row.id,
                selected: 0,
            };
        }
    }

    fn enter(&mut self, history: &mut impl History) {
        match &self.view {
            View::List => {
                let Some(row) = self.rows.get(self.selected).cloned() else {
                    return;
                };
                if row.has_actions && !row.action_keys.is_empty() {
                    self.view = View::Actions {
                        row_id: row.id,
                        selected: 0,
                    };
                } else {
                    self.run_activate(row.id, None, history);
                }
            }
            View::Actions { row_id, selected } => {
                let row_id = *row_id;
                let keys = keys_for_id(&self.rows, row_id);
                let key = keys.get(*selected).cloned();
                self.run_activate(row_id, key.as_deref(), history);
            }
        }
    }

    fn remove_selected(&mut self, history: &mut impl History) {
        let View::List = &self.view else {
            return;
        };
        let Some(id) = self.rows.get(self.selected).map(|r| r.id) else {
            return;
        };
        match history.remove(id) {
            Ok(()) => {
                self.refresh(history);
                self.status = format!("removed {id}");
            }
            Err(e) => self.status = e.to_string(),
        }
    }

    fn run_activate(&mut self, id: u32, key: Option<&str>, history: &mut impl History) {
        match history.activate(id, key) {
            Ok(()) => {
                self.status = format!("activated {id}");
                self.view = View::List;
            }
            Err(e) => self.status = e.to_string(),
        }
    }

    /// The selected row, if any.
    pub fn selected_row(&self) -> Option<&HistoryRow> {
        self.rows.get(self.selected)
    }

    /// In the actions view: the row and the chosen action.
    pub fn action_menu(&self) -> Option<(&HistoryRow, usize)> {
        let View::Actions { row_id, selected } = &self.view else {
            return None;
        };
        let row = self.rows.iter().find(|r| r.id == *row_id)?;
        Some((row, *selected))
    }

    /// Whether the user quit.
    pub fn should_quit(&self) -> bool {
        self.quit
    }
}

/// The action keys of row `id`: `default` when it lists none.
pub fn keys_for_id(rows: &[HistoryRow], id: u32) -> Vec<String> {
    rows.iter()
        .find(|r| r.id == id)
        .map(|r| {
            if r.action_keys.is_empty() {
                vec!["default".into()]
            } else {
                r.action_keys.clone()
            }
        })
        .unwrap_or_default()
}
