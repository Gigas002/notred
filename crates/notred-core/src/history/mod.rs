//! Session notification history (an SQLite-format database through turso,
//! `history` feature).

use std::path::Path;

use tokio::sync::Mutex;
use turso::{Builder, Connection, Row, Value, params};

use crate::model::Notification;
use crate::wire::{HistoryRow, HistoryState, Urgency};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS notifications (
    id            INTEGER PRIMARY KEY,
    app_id        TEXT NOT NULL,
    summary       TEXT NOT NULL,
    body          TEXT NOT NULL,
    urgency       TEXT NOT NULL,
    timeout_ms    INTEGER NOT NULL,
    icon_json     TEXT,
    action_keys   TEXT NOT NULL DEFAULT '[]',
    has_actions   INTEGER NOT NULL DEFAULT 0,
    received_at   INTEGER NOT NULL,
    state         TEXT NOT NULL DEFAULT 'active'
);
CREATE INDEX IF NOT EXISTS idx_notifications_received_at ON notifications(received_at);
CREATE INDEX IF NOT EXISTS idx_notifications_state ON notifications(state);
";

/// Query filters for [`HistoryStore::list`].
#[derive(Debug, Clone, Default)]
pub struct HistoryFilter {
    /// Only notifications still open.
    pub active_only: bool,
    /// Only this app's.
    pub app_id: Option<String>,
    /// Only those received at or after this Unix time (seconds).
    pub since: Option<i64>,
}

/// SQLite-format notification log, through turso.
pub struct HistoryStore {
    // Held across awaits; one statement at a time, as with a single SQLite handle.
    conn: Mutex<Connection>,
}

/// Why the history store failed.
#[derive(Debug, thiserror::Error)]
pub enum HistoryError {
    /// The database.
    #[error("database error: {0}")]
    Db(#[from] turso::Error),

    /// A stored icon or action list.
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),

    /// A column with a value of the wrong type.
    #[error("unexpected value in column {0}")]
    Column(usize),

    /// The file system.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

impl HistoryStore {
    /// Open or create the history database at `path`.
    ///
    /// When `flush` is true, all rows are deleted before returning.
    pub async fn open(path: &Path, flush: bool) -> Result<Self, HistoryError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Notification text (messages, login codes) is for this user only:
        // the database and the write-ahead log beside it are 0600.
        private_file(path)?;
        private_file(&wal_path(path))?;
        let db = Builder::new_local(&path.to_string_lossy()).build().await?;
        let conn = db.connect()?;
        conn.execute_batch(SCHEMA).await?;
        let store = Self {
            conn: Mutex::new(conn),
        };
        if flush {
            store.wipe().await?;
        }
        Ok(store)
    }

    /// Delete every row (startup flush).
    pub async fn wipe(&self) -> Result<(), HistoryError> {
        let conn = self.conn.lock().await;
        conn.execute("DELETE FROM notifications", ()).await?;
        Ok(())
    }

    /// Insert or replace a row for a new `Notify`.
    pub async fn upsert_active(&self, notif: &Notification) -> Result<(), HistoryError> {
        let icon_json = notif.icon.as_ref().map(serde_json::to_string).transpose()?;
        let action_keys = serde_json::to_string(&notif.action_keys)?;
        let urgency = urgency_str(notif.urgency);

        let conn = self.conn.lock().await;
        conn.execute(
            "INSERT INTO notifications (
                id, app_id, summary, body, urgency, timeout_ms,
                icon_json, action_keys, has_actions, received_at, state
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 'active')
            ON CONFLICT(id) DO UPDATE SET
                app_id = excluded.app_id,
                summary = excluded.summary,
                body = excluded.body,
                urgency = excluded.urgency,
                timeout_ms = excluded.timeout_ms,
                icon_json = excluded.icon_json,
                action_keys = excluded.action_keys,
                has_actions = excluded.has_actions,
                received_at = excluded.received_at,
                state = 'active'",
            params![
                notif.id,
                notif.app_id.as_str(),
                notif.summary.as_str(),
                notif.body.as_str(),
                urgency,
                notif.timeout_ms,
                icon_json,
                action_keys,
                i32::from(notif.has_actions),
                notif.timestamp,
            ],
        )
        .await?;
        Ok(())
    }

    /// Mark a notification as closed (row retained).
    pub async fn mark_closed(&self, id: u32) -> Result<(), HistoryError> {
        let conn = self.conn.lock().await;
        conn.execute(
            "UPDATE notifications SET state = 'closed' WHERE id = ?1",
            params![id],
        )
        .await?;
        Ok(())
    }

    /// Delete a row. Returns whether a row was removed.
    pub async fn remove(&self, id: u32) -> Result<bool, HistoryError> {
        let conn = self.conn.lock().await;
        let n = conn
            .execute("DELETE FROM notifications WHERE id = ?1", params![id])
            .await?;
        Ok(n > 0)
    }

    /// List rows matching optional filters, newest `received_at` first.
    pub async fn list(&self, filter: &HistoryFilter) -> Result<Vec<HistoryRow>, HistoryError> {
        let mut sql = String::from(
            "SELECT id, app_id, summary, body, urgency, timeout_ms, icon_json, action_keys, has_actions, received_at, state FROM notifications WHERE 1=1",
        );
        let mut bind: Vec<Value> = vec![];

        if filter.active_only {
            sql.push_str(" AND state = 'active'");
        }
        if let Some(app) = &filter.app_id {
            sql.push_str(&format!(" AND app_id = ?{}", bind.len() + 1));
            bind.push(Value::Text(app.clone()));
        }
        if let Some(since) = filter.since {
            sql.push_str(&format!(" AND received_at >= ?{}", bind.len() + 1));
            bind.push(Value::Integer(since));
        }
        sql.push_str(" ORDER BY received_at DESC");

        let conn = self.conn.lock().await;
        let mut rows = conn.query(&sql, bind).await?;
        let mut out = Vec::new();
        while let Some(row) = rows.next().await? {
            out.push(row_to_history(&row)?);
        }
        Ok(out)
    }

    /// The highest notification id stored, or `0` when empty.
    pub async fn max_id(&self) -> Result<u32, HistoryError> {
        let conn = self.conn.lock().await;
        let mut rows = conn
            .query("SELECT COALESCE(MAX(id), 0) FROM notifications", ())
            .await?;
        let max = match rows.next().await? {
            Some(row) => integer(&row, 0)?,
            None => 0,
        };
        Ok(u32::try_from(max).unwrap_or(u32::MAX))
    }

    /// Drop oldest rows until at most `max` remain (`max == 0` = unlimited).
    pub async fn enforce_cap(&self, max: u32) -> Result<(), HistoryError> {
        if max == 0 {
            return Ok(());
        }
        let conn = self.conn.lock().await;
        conn.execute(
            "DELETE FROM notifications WHERE id IN (
                SELECT id FROM notifications
                ORDER BY received_at ASC
                LIMIT MAX(0, (SELECT COUNT(*) FROM notifications) - ?1)
            )",
            params![max],
        )
        .await?;
        Ok(())
    }
}

/// Creates `path` with mode 0600 when it doesn't exist yet, and makes it 0600
/// when it does.
fn private_file(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
}

/// The write-ahead log beside the database file.
fn wal_path(path: &Path) -> std::path::PathBuf {
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    wal.into()
}

fn integer(row: &Row, idx: usize) -> Result<i64, HistoryError> {
    match row.get_value(idx)? {
        Value::Integer(i) => Ok(i),
        _ => Err(HistoryError::Column(idx)),
    }
}

fn text(row: &Row, idx: usize) -> Result<String, HistoryError> {
    match row.get_value(idx)? {
        Value::Text(s) => Ok(s),
        _ => Err(HistoryError::Column(idx)),
    }
}

fn optional_text(row: &Row, idx: usize) -> Result<Option<String>, HistoryError> {
    match row.get_value(idx)? {
        Value::Null => Ok(None),
        Value::Text(s) => Ok(Some(s)),
        _ => Err(HistoryError::Column(idx)),
    }
}

fn row_to_history(row: &Row) -> Result<HistoryRow, HistoryError> {
    let icon = optional_text(row, 6)?
        .as_deref()
        .map(serde_json::from_str)
        .transpose()?;
    let action_keys: Vec<String> = serde_json::from_str(&text(row, 7)?)?;
    let state = match text(row, 10)?.as_str() {
        "active" => HistoryState::Active,
        _ => HistoryState::Closed,
    };
    Ok(HistoryRow {
        id: integer(row, 0)? as u32,
        app_id: text(row, 1)?,
        summary: text(row, 2)?,
        body: text(row, 3)?,
        urgency: parse_urgency(text(row, 4)?),
        timeout_ms: i32::try_from(integer(row, 5)?).map_err(|_| HistoryError::Column(5))?,
        icon,
        has_actions: integer(row, 8)? != 0,
        action_keys,
        received_at: integer(row, 9)?,
        state,
    })
}

fn urgency_str(u: Urgency) -> &'static str {
    match u {
        Urgency::Low => "low",
        Urgency::Normal => "normal",
        Urgency::Critical => "critical",
    }
}

fn parse_urgency(s: String) -> Urgency {
    match s.as_str() {
        "low" => Urgency::Low,
        "critical" => Urgency::Critical,
        _ => Urgency::Normal,
    }
}

/// Default history DB path: `$XDG_CACHE_HOME/notred/history.db`.
pub fn default_history_path() -> std::path::PathBuf {
    let base = std::env::var("XDG_CACHE_HOME").unwrap_or_else(|_| {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/root".into());
        format!("{home}/.cache")
    });
    std::path::PathBuf::from(base)
        .join("notred")
        .join("history.db")
}

#[cfg(test)]
mod tests;
