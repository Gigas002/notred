//! Draws the history screen from its view model: the header, the list or the actions,
//! the detail, and the key hints at the bottom.

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};

use super::view_model::{BodyVm, HistoryVm};
use crate::widgets::{actions, detail, footer, header, history_list};

#[cfg(test)]
mod tests;

/// Draws `vm` on `f`.
pub fn draw(f: &mut Frame, vm: &HistoryVm) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(4),
            Constraint::Length(2),
        ])
        .split(f.area());

    header::render(f, chunks[0], &vm.header);
    match &vm.body {
        BodyVm::List(lines) => history_list::render(f, chunks[1], lines),
        BodyVm::Actions { title, lines } => actions::render(f, chunks[1], title, lines),
        BodyVm::Empty => {}
    }
    detail::render(f, chunks[2], &vm.detail);
    footer::render(f, chunks[3]);
}
