//! The socket client notredctl and `notred ping` use: one connection, a request at a time,
//! each answered before the next (or, after [`Client::subscribe`], lines until the daemon
//! goes).

use std::path::Path;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::UnixStream;

use notred_core::IpcError;
use notred_core::ipc::codec;
use notred_core::wire::{Cmd, HistoryRow, MinimalNotification, OkPayload, Request, Response};

/// A connection to the daemon: one request at a time, each answered before the next.
pub struct Client {
    reader: BufReader<tokio::net::unix::OwnedReadHalf>,
    write: tokio::net::unix::OwnedWriteHalf,
}

impl Client {
    /// Connects to the daemon at `socket_path`.
    ///
    /// # Errors
    ///
    /// [`IpcError::Io`] when nothing listens there.
    pub async fn connect(socket_path: &Path) -> Result<Self, IpcError> {
        let stream = UnixStream::connect(socket_path).await?;
        let (read, write) = stream.into_split();
        Ok(Self {
            reader: BufReader::new(read),
            write,
        })
    }

    /// Asks whether the daemon answers.
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a bad line or the socket ([`IpcError`]).
    pub async fn ping(&mut self) -> Result<(), IpcError> {
        codec::write_request(&mut self.write, &Request::new(Cmd::Ping)).await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(ok)) if ok.payload == OkPayload::Pong => Ok(()),
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            _ => Err(IpcError::UnexpectedResponse("ping")),
        }
    }

    /// The active notifications.
    ///
    /// # Errors
    ///
    /// The daemon's refusal, a bad line or the socket ([`IpcError`]).
    pub async fn list(&mut self) -> Result<Vec<MinimalNotification>, IpcError> {
        codec::write_request(&mut self.write, &Request::new(Cmd::List)).await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(ok)) => match ok.payload {
                OkPayload::Items { items } => Ok(items),
                _ => Err(IpcError::UnexpectedResponse("list payload")),
            },
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("list")),
        }
    }

    /// Dismiss one notification by id. Returns an error if the id was not found.
    pub async fn dismiss(&mut self, id: u32) -> Result<(), IpcError> {
        codec::write_request(&mut self.write, &Request::new(Cmd::Dismiss { id })).await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(_)) => Ok(()),
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("dismiss")),
        }
    }

    /// Dismiss all active notifications.
    pub async fn close_all(&mut self) -> Result<(), IpcError> {
        codec::write_request(&mut self.write, &Request::new(Cmd::CloseAll)).await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(_)) => Ok(()),
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("close_all")),
        }
    }

    /// Activate a notification action (key defaults to `"default"` on the server).
    pub async fn activate(&mut self, id: u32, key: Option<&str>) -> Result<(), IpcError> {
        codec::write_request(
            &mut self.write,
            &Request::new(Cmd::Activate {
                id,
                key: key.map(str::to_owned),
            }),
        )
        .await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(_)) => Ok(()),
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("activate")),
        }
    }

    /// Report a pointer gesture; runs matching `[events]` hook or default policy.
    pub async fn input(&mut self, id: u32, event_kind: &str) -> Result<(), IpcError> {
        codec::write_request(
            &mut self.write,
            &Request::new(Cmd::Input {
                id,
                event_kind: event_kind.to_string(),
            }),
        )
        .await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(_)) => Ok(()),
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("input")),
        }
    }

    /// Re-read daemon config from disk.
    pub async fn reload(&mut self) -> Result<(), IpcError> {
        codec::write_request(&mut self.write, &Request::new(Cmd::Reload)).await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(_)) => Ok(()),
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("reload")),
        }
    }

    /// Hold new notifications until [`Self::unpause`].
    pub async fn pause(&mut self) -> Result<(), IpcError> {
        codec::write_request(&mut self.write, &Request::new(Cmd::Pause)).await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(_)) => Ok(()),
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("pause")),
        }
    }

    /// Resume surfacing held notifications.
    pub async fn unpause(&mut self) -> Result<(), IpcError> {
        codec::write_request(&mut self.write, &Request::new(Cmd::Unpause)).await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(_)) => Ok(()),
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("unpause")),
        }
    }

    /// Session history snapshot.
    pub async fn list_history(
        &mut self,
        active_only: Option<bool>,
        app_id: Option<String>,
        since: Option<i64>,
    ) -> Result<Vec<HistoryRow>, IpcError> {
        codec::write_request(
            &mut self.write,
            &Request::new(Cmd::ListHistory {
                active_only,
                app_id,
                since,
            }),
        )
        .await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(ok)) => match ok.payload {
                OkPayload::History { rows } => Ok(rows),
                _ => Err(IpcError::UnexpectedResponse("list_history payload")),
            },
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("list_history")),
        }
    }

    /// Remove a history row; dismiss on FDN if still active.
    pub async fn remove(&mut self, id: u32) -> Result<(), IpcError> {
        codec::write_request(&mut self.write, &Request::new(Cmd::Remove { id })).await?;
        match codec::read_response(&mut self.reader).await? {
            Some(Response::Ok(_)) => Ok(()),
            Some(Response::Err(e)) => Err(IpcError::ServerError(e.error.message)),
            None => Err(IpcError::UnexpectedResponse("remove")),
        }
    }

    /// Invoke `on_line` for each NDJSON response line until EOF.
    pub async fn subscribe<F>(&mut self, mut on_line: F) -> Result<(), IpcError>
    where
        F: FnMut(&str) -> Result<(), IpcError>,
    {
        codec::write_request(&mut self.write, &Request::new(Cmd::Subscribe)).await?;
        loop {
            let mut line = String::new();
            let n = self.reader.read_line(&mut line).await?;
            if n == 0 {
                break;
            }
            on_line(line.trim_end())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
