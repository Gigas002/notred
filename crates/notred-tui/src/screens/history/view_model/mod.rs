//! What the history screen shows, built from its state: plain data, no drawing.

use notred_core::wire::{HistoryRow, HistoryState, Urgency};
use notred_tui_ui::atoms::{marker, truncate};

use super::{HistoryScreen, View, keys_for_id};

#[cfg(test)]
mod tests;

/// The whole screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryVm {
    /// The box at the top.
    pub header: HeaderVm,
    /// The list or the actions.
    pub body: BodyVm,
    /// The selected row's detail.
    pub detail: String,
}

/// The box at the top: how many rows, and the status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderVm {
    /// ` notred-tui — N notification(s) `.
    pub title: String,
    /// The status, or ` connected via notredctl ` without one.
    pub status: String,
}

/// The middle of the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyVm {
    /// The history: a line per row.
    List(Vec<LineVm>),
    /// A row's actions, under a title.
    Actions {
        /// ` Actions — #ID summary `.
        title: String,
        /// A line per action.
        lines: Vec<LineVm>,
    },
    /// Nothing (the actions of a row that's gone).
    Empty,
}

/// A line of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineVm {
    /// Its text, the marker first.
    pub text: String,
    /// Whether it is the selected one.
    pub selected: bool,
}

/// The screen for `screen`.
pub fn build(screen: &HistoryScreen) -> HistoryVm {
    HistoryVm {
        header: HeaderVm {
            title: format!(" notred-tui — {} notification(s) ", screen.rows.len()),
            status: if screen.status.is_empty() {
                " connected via notredctl ".to_owned()
            } else {
                format!(" {} ", screen.status)
            },
        },
        body: body(screen),
        detail: screen
            .selected_row()
            .map(|r| {
                format!(
                    "#{id}  {urgency}  {app_id}\n{body}",
                    id = r.id,
                    urgency = urgency_label(r),
                    app_id = r.app_id,
                    body = r.body,
                )
            })
            .unwrap_or_else(|| "No notifications.".into()),
    }
}

fn body(screen: &HistoryScreen) -> BodyVm {
    match &screen.view {
        View::List => BodyVm::List(
            screen
                .rows
                .iter()
                .enumerate()
                .map(|(i, row)| LineVm {
                    text: format!(
                        "{} {:>4}  {:<16}  {:<8}  {}",
                        marker(i == screen.selected),
                        row.id,
                        truncate(&row.app_id, 16),
                        state_label(row),
                        truncate(&row.summary, 40),
                    ),
                    selected: i == screen.selected,
                })
                .collect(),
        ),
        View::Actions { row_id, .. } => {
            let Some((row, selected)) = screen.action_menu() else {
                return BodyVm::Empty;
            };
            BodyVm::Actions {
                title: format!(" Actions — #{} {} ", row.id, truncate(&row.summary, 30)),
                lines: keys_for_id(&screen.rows, *row_id)
                    .iter()
                    .enumerate()
                    .map(|(i, key)| LineVm {
                        text: format!("{} {key}", marker(i == selected)),
                        selected: i == selected,
                    })
                    .collect(),
            }
        }
    }
}

/// `active` or `closed`.
pub fn state_label(row: &HistoryRow) -> &'static str {
    match row.state {
        HistoryState::Active => "active",
        HistoryState::Closed => "closed",
    }
}

/// `low`, `normal` or `critical`.
pub fn urgency_label(row: &HistoryRow) -> &'static str {
    match row.urgency {
        Urgency::Low => "low",
        Urgency::Normal => "normal",
        Urgency::Critical => "critical",
    }
}
