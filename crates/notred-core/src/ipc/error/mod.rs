use thiserror::Error;

/// Why an IPC call failed.
#[derive(Debug, Error)]
pub enum IpcError {
    /// The socket.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// A line that isn't a message.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// The daemon answered something else than the request asks for (the request named).
    #[error("unexpected IPC response: {0}")]
    UnexpectedResponse(&'static str),

    /// The daemon refused the request (its message).
    #[error("server error: {0}")]
    ServerError(String),
}

#[cfg(test)]
mod tests;
