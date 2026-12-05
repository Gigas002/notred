//! Resolved settings for `notredctl` (CLI > defaults).

use std::path::PathBuf;

use crate::cli::Command;
use crate::error::CtlError;

/// What notredctl runs: the socket and the command.
#[derive(Debug, Clone)]
pub struct Settings {
    /// The daemon's socket.
    pub socket_path: PathBuf,
    /// The command to run.
    pub command: Command,
}

/// The settings from the flags: `socket`, else `notred.sock` in `runtime_dir` (the
/// caller's `$XDG_RUNTIME_DIR`).
///
/// # Errors
///
/// [`CtlError::DaemonUnreachable`] when there is neither.
pub fn resolve(
    socket: Option<PathBuf>,
    runtime_dir: Option<PathBuf>,
    command: Command,
) -> Result<Settings, CtlError> {
    let socket_path = match socket {
        Some(socket) => socket,
        None => default_socket_path(runtime_dir)?,
    };
    Ok(Settings {
        socket_path,
        command,
    })
}

fn default_socket_path(runtime_dir: Option<PathBuf>) -> Result<PathBuf, CtlError> {
    let dir = runtime_dir
        .ok_or_else(|| CtlError::DaemonUnreachable("XDG_RUNTIME_DIR not set".to_owned()))?;
    Ok(dir.join("notred.sock"))
}

#[cfg(test)]
mod tests;
