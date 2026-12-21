//! notred-tui's loop: [`run`] draws the screen, waits up to 200 ms for a key, then takes
//! in the subscription's news. The terminal's input, the news, the terminal and the
//! [`History`] are given to it, so the tests run the real loop with fakes. [`input`] is
//! the real terminal's reader.

use std::io;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use notred_app::ctl::{CtlError, SubscribeEvent};
use notred_core::wire::HistoryRow;
use ratatui::Terminal;
use ratatui::backend::Backend;

use crate::screens::history::{HistoryScreen, view, view_model};

pub mod input;

#[cfg(test)]
mod tests;

/// notred's history, for what keys ask of it.
pub trait History {
    /// The rows.
    ///
    /// # Errors
    ///
    /// Why they couldn't be read.
    fn list_history(&mut self) -> Result<Vec<HistoryRow>, CtlError>;

    /// Removes row `id`.
    ///
    /// # Errors
    ///
    /// Why it couldn't be removed.
    fn remove(&mut self, id: u32) -> Result<(), CtlError>;

    /// Invokes `key` on notification `id` (the default action without one).
    ///
    /// # Errors
    ///
    /// Why it couldn't be invoked.
    fn activate(&mut self, id: u32, key: Option<&str>) -> Result<(), CtlError>;
}

/// What the loop runs on.
pub struct Ports<'a, B: Backend, H: History> {
    /// The terminal's input.
    pub input: Receiver<input::Input>,
    /// The subscription's news.
    pub news: Receiver<SubscribeEvent>,
    /// The terminal drawn on.
    pub terminal: &'a mut Terminal<B>,
    /// The history.
    pub history: &'a mut H,
}

/// Runs `screen` until the user quits or the input ends.
///
/// # Errors
///
/// When the terminal can't be drawn on or read.
pub fn run<B, H>(screen: &mut HistoryScreen, ports: Ports<'_, B, H>) -> io::Result<()>
where
    B: Backend,
    H: History,
    B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    let Ports {
        input,
        news,
        terminal,
        history,
    } = ports;

    loop {
        let vm = view_model::build(screen);
        terminal
            .draw(|f| view::draw(f, &vm))
            .map_err(io::Error::other)?;
        if screen.should_quit() {
            break;
        }
        match input.recv_timeout(Duration::from_millis(200)) {
            Ok(input::Input::Key(key)) => screen.key(key, history),
            Ok(input::Input::Other) | Err(RecvTimeoutError::Timeout) => {}
            Ok(input::Input::Failed(e)) => return Err(io::Error::other(e)),
            Err(RecvTimeoutError::Disconnected) => break,
        }
        while let Ok(event) = news.try_recv() {
            screen.news(event, history);
        }
        if screen.should_quit() {
            break;
        }
    }
    Ok(())
}
