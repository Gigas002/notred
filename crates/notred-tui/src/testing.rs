//! Fakes at the loop's ports and fixtures for the tests: a history in memory that records
//! what it was asked, rows, and a screen's text.

use notred_app::ctl::CtlError;
use notred_core::wire::{HistoryRow, HistoryState, Urgency};
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use crate::screens::history::{HistoryScreen, view, view_model};
use crate::ui::History;
use crate::ui::input::{Key, KeyCode};

/// A row: `app` `mail`, critical, closed, `keys` its actions.
pub fn row(id: u32, summary: &str, keys: &[&str]) -> HistoryRow {
    HistoryRow {
        id,
        app_id: "mail".into(),
        summary: summary.into(),
        body: "the body text".into(),
        urgency: Urgency::Critical,
        timeout_ms: 0,
        icon: None,
        has_actions: !keys.is_empty(),
        action_keys: keys.iter().map(|k| (*k).to_owned()).collect(),
        received_at: 0,
        state: HistoryState::Closed,
    }
}

/// `code` without Control.
pub fn key(code: KeyCode) -> Key {
    Key { code, ctrl: false }
}

/// `screen` drawn `width` × `height`, row by row.
pub fn text(screen: &HistoryScreen, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|f| view::draw(f, &view_model::build(screen)))
        .unwrap();
    let buffer = terminal.backend().buffer();
    buffer
        .content()
        .chunks(buffer.area.width as usize)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>() + "\n")
        .collect()
}

/// A history in memory: its rows, the calls it got, and calls it fails with a message.
#[derive(Default)]
pub struct FakeHistory {
    /// The rows; `remove` takes one out.
    pub rows: Vec<HistoryRow>,
    /// Each call: `list`, `remove ID`, `activate ID KEY`.
    pub calls: Vec<String>,
    /// Calls starting with this fail with `notredctl failed: nope`.
    pub fail: Option<&'static str>,
}

impl FakeHistory {
    /// A history of `rows`.
    pub fn new(rows: Vec<HistoryRow>) -> Self {
        Self {
            rows,
            ..Self::default()
        }
    }

    fn call(&mut self, call: String) -> Result<(), CtlError> {
        let fails = self.fail.is_some_and(|f| call.starts_with(f));
        self.calls.push(call);
        if fails {
            Err(CtlError::Command("nope".into()))
        } else {
            Ok(())
        }
    }
}

impl History for FakeHistory {
    fn list_history(&mut self) -> Result<Vec<HistoryRow>, CtlError> {
        self.call("list".into())?;
        Ok(self.rows.clone())
    }

    fn remove(&mut self, id: u32) -> Result<(), CtlError> {
        self.call(format!("remove {id}"))?;
        self.rows.retain(|r| r.id != id);
        Ok(())
    }

    fn activate(&mut self, id: u32, key: Option<&str>) -> Result<(), CtlError> {
        self.call(format!("activate {id} {}", key.unwrap_or("-")))
    }
}
