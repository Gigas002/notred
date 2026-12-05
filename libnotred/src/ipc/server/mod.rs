use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::broadcast;

#[cfg(feature = "history")]
use crate::history::HistoryFilter;
#[cfg(feature = "history")]
use crate::host::state::HistoryError;
use crate::host::state::{ActivateError, HostState, InputError, RuntimeConfig};
use crate::ipc::IpcError;
use crate::ipc::codec;
use crate::model::CloseReason;
use crate::wire::{Cmd, ErrorCode, Event, OkPayload, Request, Response};

/// The daemon's socket server: a task per connection.
pub struct Server {
    socket_path: PathBuf,
    state: Arc<HostState>,
    reload: Option<Arc<dyn Fn() -> Result<RuntimeConfig, String> + Send + Sync>>,
}

impl Server {
    /// A server at `socket_path` over `state`; `reload` re-reads the config.
    pub fn new(
        socket_path: impl Into<PathBuf>,
        state: Arc<HostState>,
        reload: Option<Arc<dyn Fn() -> Result<RuntimeConfig, String> + Send + Sync>>,
    ) -> Self {
        Self {
            socket_path: socket_path.into(),
            state,
            reload,
        }
    }

    /// Where it listens.
    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    /// Listens until an error.
    ///
    /// # Errors
    ///
    /// When the socket can't be bound or accepting fails.
    pub async fn run(&self) -> Result<(), IpcError> {
        let _ = std::fs::remove_file(&self.socket_path);
        if let Some(parent) = self.socket_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let listener = UnixListener::bind(&self.socket_path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&self.socket_path, std::fs::Permissions::from_mode(0o600))?;
        }
        tracing::info!(path = %self.socket_path.display(), "IPC server listening");

        loop {
            let (stream, _) = listener.accept().await?;
            let state = Arc::clone(&self.state);
            let reload = self.reload.clone();
            tokio::spawn(async move {
                if let Err(e) = handle_connection(stream, state, reload).await {
                    tracing::warn!(%e, "IPC connection ended with error");
                }
            });
        }
    }
}

async fn handle_connection(
    stream: UnixStream,
    state: Arc<HostState>,
    reload: Option<Arc<dyn Fn() -> Result<RuntimeConfig, String> + Send + Sync>>,
) -> Result<(), IpcError> {
    let (read, mut write) = stream.into_split();
    let mut reader = BufReader::new(read);

    loop {
        let req = match codec::read_request(&mut reader).await {
            Ok(Some(r)) => r,
            Ok(None) => return Ok(()),
            // Not a valid request: say so and keep the connection, as in
            // subscribe mode, rather than hanging up without an answer.
            Err(IpcError::Json(e)) => {
                let resp = Response::err(ErrorCode::InvalidRequest, e.to_string());
                codec::write_response(&mut write, &resp).await?;
                continue;
            }
            Err(e) => return Err(e),
        };

        if !dispatch(&mut reader, &mut write, req, &state, reload.as_deref()).await? {
            return Ok(());
        }
    }
}

struct CmdContext<'a> {
    state: &'a HostState,
    reload: Option<&'a (dyn Fn() -> Result<RuntimeConfig, String> + Send + Sync)>,
}

async fn handle_cmd<W>(write: &mut W, req: Request, ctx: &CmdContext<'_>) -> Result<(), IpcError>
where
    W: AsyncWriteExt + Unpin,
{
    match req.cmd {
        Cmd::Ping => {
            codec::write_response(write, &Response::ok(OkPayload::Pong)).await?;
        }
        Cmd::List => {
            let items = ctx.state.queue.snapshot().await;
            codec::write_response(write, &Response::ok(OkPayload::Items { items })).await?;
        }
        Cmd::Dismiss { id } => {
            if ctx
                .state
                .queue
                .close(id, CloseReason::DismissedByUser)
                .await
            {
                codec::write_response(write, &Response::ok(OkPayload::Ok)).await?;
            } else {
                codec::write_response(
                    write,
                    &Response::err(ErrorCode::NotFound, format!("notification {id} not found")),
                )
                .await?;
            }
        }
        Cmd::CloseAll => {
            ctx.state
                .queue
                .close_all(CloseReason::DismissedByUser)
                .await;
            codec::write_response(write, &Response::ok(OkPayload::Ok)).await?;
        }
        Cmd::Activate { id, key } => match ctx.state.activate(id, key).await {
            Ok(()) => {
                codec::write_response(write, &Response::ok(OkPayload::Ok)).await?;
            }
            Err(ActivateError::NotFound) => {
                codec::write_response(
                    write,
                    &Response::err(ErrorCode::NotFound, format!("notification {id} not found")),
                )
                .await?;
            }
            Err(ActivateError::InvalidActionKey { key }) => {
                codec::write_response(
                    write,
                    &Response::err(
                        ErrorCode::InvalidRequest,
                        format!("unknown action key {key:?}"),
                    ),
                )
                .await?;
            }
        },
        Cmd::Input { id, event_kind } => match ctx.state.handle_input(id, &event_kind).await {
            Ok(()) => {
                codec::write_response(write, &Response::ok(OkPayload::Ok)).await?;
            }
            Err(InputError::NotFound) => {
                codec::write_response(
                    write,
                    &Response::err(ErrorCode::NotFound, format!("notification {id} not found")),
                )
                .await?;
            }
            Err(InputError::InvalidEventKind { kind }) => {
                codec::write_response(
                    write,
                    &Response::err(
                        ErrorCode::InvalidRequest,
                        format!("unknown event_kind {kind:?}"),
                    ),
                )
                .await?;
            }
            Err(InputError::InvalidActionKey { key }) => {
                codec::write_response(
                    write,
                    &Response::err(
                        ErrorCode::InvalidRequest,
                        format!("unknown action key {key:?}"),
                    ),
                )
                .await?;
            }
        },
        Cmd::Reload => match ctx.reload {
            Some(reload) => match reload() {
                Ok(cfg) => {
                    ctx.state.apply_config(cfg).await;
                    codec::write_response(write, &Response::ok(OkPayload::Ok)).await?;
                }
                Err(msg) => {
                    codec::write_response(write, &Response::err(ErrorCode::InvalidRequest, msg))
                        .await?;
                }
            },
            None => {
                codec::write_response(
                    write,
                    &Response::err(ErrorCode::NotImplemented, "reload not configured"),
                )
                .await?;
            }
        },
        Cmd::Pause => {
            ctx.state.set_paused(true).await;
            codec::write_response(write, &Response::ok(OkPayload::Ok)).await?;
        }
        Cmd::Unpause => {
            ctx.state.set_paused(false).await;
            codec::write_response(write, &Response::ok(OkPayload::Ok)).await?;
        }
        Cmd::ListHistory {
            active_only,
            app_id,
            since,
        } => {
            #[cfg(feature = "history")]
            {
                let filter = HistoryFilter {
                    active_only: active_only.unwrap_or(false),
                    app_id,
                    since,
                };
                match ctx.state.list_history(filter).await {
                    Ok(rows) => {
                        codec::write_response(write, &Response::ok(OkPayload::History { rows }))
                            .await?;
                    }
                    Err(HistoryError::Disabled) => {
                        codec::write_response(
                            write,
                            &Response::err(ErrorCode::NotImplemented, "history disabled"),
                        )
                        .await?;
                    }
                    Err(HistoryError::NotFound) => {
                        codec::write_response(
                            write,
                            &Response::err(ErrorCode::NotFound, "history not available"),
                        )
                        .await?;
                    }
                }
            }
            #[cfg(not(feature = "history"))]
            {
                let _ = (active_only, app_id, since);
                codec::write_response(
                    write,
                    &Response::err(ErrorCode::NotImplemented, "history feature not compiled"),
                )
                .await?;
            }
        }
        Cmd::Remove { id } => {
            #[cfg(feature = "history")]
            {
                match ctx.state.remove_history(id).await {
                    Ok(()) => {
                        codec::write_response(write, &Response::ok(OkPayload::Ok)).await?;
                    }
                    Err(HistoryError::NotFound) => {
                        codec::write_response(
                            write,
                            &Response::err(
                                ErrorCode::NotFound,
                                format!("notification {id} not found"),
                            ),
                        )
                        .await?;
                    }
                    Err(HistoryError::Disabled) => {
                        codec::write_response(
                            write,
                            &Response::err(ErrorCode::NotImplemented, "history disabled"),
                        )
                        .await?;
                    }
                }
            }
            #[cfg(not(feature = "history"))]
            {
                let _ = id;
                codec::write_response(
                    write,
                    &Response::err(ErrorCode::NotImplemented, "history feature not compiled"),
                )
                .await?;
            }
        }
        Cmd::Subscribe => {
            return Err(IpcError::UnexpectedResponse("subscribe in handle_cmd"));
        }
    }
    Ok(())
}

/// Returns `true` to keep reading requests on this connection.
async fn dispatch<R, W>(
    reader: &mut R,
    write: &mut W,
    req: Request,
    state: &Arc<HostState>,
    reload: Option<&(dyn Fn() -> Result<RuntimeConfig, String> + Send + Sync)>,
) -> Result<bool, IpcError>
where
    R: AsyncBufReadExt + Unpin,
    W: AsyncWriteExt + Unpin,
{
    if matches!(req.cmd, Cmd::Subscribe) {
        run_subscribe(reader, write, state, reload).await?;
        return Ok(false);
    }

    let ctx = CmdContext { state, reload };
    handle_cmd(write, req, &ctx).await?;
    Ok(true)
}

/// Tracks last emitted event to suppress consecutive duplicates.
struct SubscribeDedup {
    last_items: Vec<crate::wire::MinimalNotification>,
    #[cfg_attr(not(feature = "history"), allow(dead_code))]
    last_was_history_changed: bool,
}

impl SubscribeDedup {
    fn new(initial_items: Vec<crate::wire::MinimalNotification>) -> Self {
        Self {
            last_items: initial_items,
            last_was_history_changed: false,
        }
    }

    /// Returns `true` if the snapshot differs from the last sent one.
    fn should_send_update(&mut self, items: &[crate::wire::MinimalNotification]) -> bool {
        if self.last_items == items {
            return false;
        }
        self.last_items = items.to_vec();
        self.last_was_history_changed = false;
        true
    }

    /// Returns `true` if we should emit a `history_changed` (suppresses consecutive).
    #[cfg(feature = "history")]
    fn should_send_history_changed(&mut self) -> bool {
        if self.last_was_history_changed {
            return false;
        }
        self.last_was_history_changed = true;
        true
    }

    fn mark_other_event(&mut self) {
        self.last_was_history_changed = false;
    }
}

async fn run_subscribe<R, W>(
    reader: &mut R,
    write: &mut W,
    state: &Arc<HostState>,
    reload: Option<&(dyn Fn() -> Result<RuntimeConfig, String> + Send + Sync)>,
) -> Result<(), IpcError>
where
    R: AsyncBufReadExt + Unpin,
    W: AsyncWriteExt + Unpin,
{
    let mut change_rx = state.queue.subscribe_changes();
    let mut reload_rx = state.subscribe_reload();

    let items = state.queue.snapshot().await;
    codec::write_response(
        write,
        &Response::ok(OkPayload::Event {
            event: Event::Update {
                items: items.clone(),
            },
        }),
    )
    .await?;

    let mut dedup = SubscribeDedup::new(items);
    let mut line_buf = String::new();
    let ctx = CmdContext { state, reload };

    #[cfg(feature = "history")]
    {
        let mut history_rx = state.subscribe_history_changes();
        loop {
            tokio::select! {
                result = change_rx.recv() => {
                    if !handle_change_event(result, write, state, &mut change_rx, &mut dedup).await? {
                        break;
                    }
                }
                result = reload_rx.recv() => {
                    if !handle_reload_event(result, write, &mut dedup).await? {
                        break;
                    }
                }
                result = history_rx.recv() => {
                    if !handle_history_event(result, write, &mut history_rx, &mut dedup).await? {
                        break;
                    }
                }
                n = reader.read_line(&mut line_buf) => {
                    if !handle_subscribe_line(n?, &mut line_buf, reader, write, &ctx).await? {
                        break;
                    }
                }
            }
        }
    }

    #[cfg(not(feature = "history"))]
    {
        loop {
            tokio::select! {
                result = change_rx.recv() => {
                    if !handle_change_event(result, write, state, &mut change_rx, &mut dedup).await? {
                        break;
                    }
                }
                result = reload_rx.recv() => {
                    if !handle_reload_event(result, write, &mut dedup).await? {
                        break;
                    }
                }
                n = reader.read_line(&mut line_buf) => {
                    if !handle_subscribe_line(n?, &mut line_buf, reader, write, &ctx).await? {
                        break;
                    }
                }
            }
        }
    }

    Ok(())
}

/// Drain all pending signals from a broadcast receiver so rapid-fire events coalesce.
fn drain_broadcast(rx: &mut broadcast::Receiver<()>) {
    while let Ok(()) | Err(broadcast::error::TryRecvError::Lagged(_)) = rx.try_recv() {}
}

async fn handle_change_event<W>(
    result: Result<(), broadcast::error::RecvError>,
    write: &mut W,
    state: &HostState,
    change_rx: &mut broadcast::Receiver<()>,
    dedup: &mut SubscribeDedup,
) -> Result<bool, IpcError>
where
    W: AsyncWriteExt + Unpin,
{
    match result {
        Ok(()) | Err(broadcast::error::RecvError::Lagged(_)) => {
            tokio::task::yield_now().await;
            drain_broadcast(change_rx);
            let items = state.queue.snapshot().await;
            if dedup.should_send_update(&items) {
                codec::write_response(
                    write,
                    &Response::ok(OkPayload::Event {
                        event: Event::Update { items },
                    }),
                )
                .await?;
            }
            Ok(true)
        }
        Err(broadcast::error::RecvError::Closed) => Ok(false),
    }
}

async fn handle_reload_event<W>(
    result: Result<(), broadcast::error::RecvError>,
    write: &mut W,
    dedup: &mut SubscribeDedup,
) -> Result<bool, IpcError>
where
    W: AsyncWriteExt + Unpin,
{
    match result {
        Ok(()) | Err(broadcast::error::RecvError::Lagged(_)) => {
            dedup.mark_other_event();
            codec::write_response(
                write,
                &Response::ok(OkPayload::Event {
                    event: Event::Reload,
                }),
            )
            .await?;
            Ok(true)
        }
        Err(broadcast::error::RecvError::Closed) => Ok(false),
    }
}

#[cfg(feature = "history")]
async fn handle_history_event<W>(
    result: Result<(), broadcast::error::RecvError>,
    write: &mut W,
    history_rx: &mut broadcast::Receiver<()>,
    dedup: &mut SubscribeDedup,
) -> Result<bool, IpcError>
where
    W: AsyncWriteExt + Unpin,
{
    match result {
        Ok(()) | Err(broadcast::error::RecvError::Lagged(_)) => {
            tokio::task::yield_now().await;
            drain_broadcast(history_rx);
            if dedup.should_send_history_changed() {
                codec::write_response(
                    write,
                    &Response::ok(OkPayload::Event {
                        event: Event::HistoryChanged,
                    }),
                )
                .await?;
            }
            Ok(true)
        }
        Err(broadcast::error::RecvError::Closed) => Ok(false),
    }
}

async fn handle_subscribe_line<R, W>(
    n: usize,
    line_buf: &mut String,
    _reader: &mut R,
    write: &mut W,
    ctx: &CmdContext<'_>,
) -> Result<bool, IpcError>
where
    R: AsyncBufReadExt + Unpin,
    W: AsyncWriteExt + Unpin,
{
    if n == 0 {
        return Ok(false);
    }
    let req: Request = match serde_json::from_str(line_buf.trim()) {
        Ok(r) => r,
        Err(e) => {
            codec::write_response(
                write,
                &Response::err(ErrorCode::InvalidRequest, e.to_string()),
            )
            .await?;
            line_buf.clear();
            return Ok(true);
        }
    };
    line_buf.clear();
    if matches!(req.cmd, Cmd::Subscribe) {
        codec::write_response(
            write,
            &Response::err(ErrorCode::InvalidRequest, "already subscribed"),
        )
        .await?;
        return Ok(true);
    }
    handle_cmd(write, req, ctx).await?;
    Ok(true)
}

#[cfg(test)]
mod tests;
