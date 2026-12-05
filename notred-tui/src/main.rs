//! notred-tui: a terminal manager of notred's history, through `notredctl`.

mod app;
mod cli;
mod config;
mod logger;
mod screens;
mod settings;
#[cfg(test)]
mod testing;
mod ui;
mod widgets;

use std::io;
use std::process::ExitCode;

use clap::Parser;

use crate::cli::Cli;
use crate::config::FileConfig;
use crate::settings::resolve;

fn main() -> ExitCode {
    let cli = Cli::parse();

    let file = match FileConfig::load(cli.config.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(1);
        }
    };

    let settings = resolve(&cli, file);
    logger::init();

    match app::run(&settings) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(%err, "notred-tui failed");
            if err.kind() == io::ErrorKind::Unsupported {
                ExitCode::from(2)
            } else {
                ExitCode::from(1)
            }
        }
    }
}
