//! Starting notred-tui: `notredctl ping`, the subscription, the first read of the history
//! (stopping when history is unavailable), the terminal (and putting it back), and
//! `notredctl` as the loop's [`History`] port.

use std::io;
use std::sync::mpsc;

use notred_app::ctl::{Ctl, CtlError};
use notred_core::wire::HistoryRow;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::ExecutableCommand;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};

use crate::screens::history::HistoryScreen;
use crate::settings::Settings;
use crate::ui::{self, History, Ports, input};

#[cfg(test)]
mod tests;

impl History for Ctl {
    fn list_history(&mut self) -> Result<Vec<HistoryRow>, CtlError> {
        Ctl::list_history(self)
    }

    fn remove(&mut self, id: u32) -> Result<(), CtlError> {
        Ctl::remove(self, id)
    }

    fn activate(&mut self, id: u32, key: Option<&str>) -> Result<(), CtlError> {
        Ctl::activate(self, id, key)
    }
}

/// Runs notred-tui with `settings` until the user quits.
///
/// # Errors
///
/// [`io::ErrorKind::NotConnected`] when `notredctl ping` fails,
/// [`io::ErrorKind::Unsupported`] when history is unavailable, or the terminal's error.
pub fn run(settings: &Settings) -> io::Result<()> {
    let mut ctl = Ctl::new(settings.ctl.clone(), settings.socket.clone());

    ctl.ping()
        .map_err(|e| io::Error::new(io::ErrorKind::NotConnected, e.to_string()))?;

    let (news_tx, news_rx) = mpsc::channel();
    let _subscribe_handle = ctl
        .spawn_subscribe(news_tx)
        .map_err(|e| io::Error::other(e.to_string()))?;

    let mut screen = HistoryScreen::new();
    screen.refresh(&mut ctl);
    if screen.rows.is_empty() && screen.status.contains("history unavailable") {
        eprintln!("{}", screen.status);
        eprintln!("Requires notred + notredctl built with the `history` feature.");
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "history required",
        ));
    }

    enable_raw_mode()?;
    io::stdout().execute(EnterAlternateScreen)?;
    let (input_tx, input_rx) = mpsc::channel();
    input::spawn_reader(input_tx);
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;

    let ports = Ports {
        input: input_rx,
        news: news_rx,
        terminal: &mut terminal,
        history: &mut ctl,
    };
    let result = ui::run(&mut screen, ports);

    disable_raw_mode()?;
    io::stdout().execute(LeaveAlternateScreen)?;
    result
}
