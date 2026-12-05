//! NDJSON IPC wire types (`docs/IPC.md` v1).

use serde::{Deserialize, Serialize};

/// The protocol's version.
pub const V: u8 = 1;

/// Consumer → daemon request.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Request {
    /// The protocol's version, [`V`].
    pub v: u8,
    /// The command.
    #[serde(flatten)]
    pub cmd: Cmd,
}

impl Request {
    /// `cmd` at this version.
    pub fn new(cmd: Cmd) -> Self {
        Self { v: V, cmd }
    }
}

/// Request commands (`docs/IPC.md`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Cmd {
    /// Is the daemon there? (`pong`)
    Ping,
    /// Stream [`Event`]s until the connection closes.
    Subscribe,
    /// The active notifications.
    List,
    /// Dismiss one active notification by id (emits FDN `NotificationClosed`).
    Dismiss {
        /// The notification.
        id: u32,
    },
    /// Dismiss all active notifications.
    CloseAll,
    /// User chose an action; emits FDN `ActionInvoked` (key defaults to `"default"`).
    Activate {
        /// The notification.
        id: u32,
        /// The action's key.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<String>,
    },
    /// Re-read daemon config from disk.
    Reload,
    /// Stop surfacing new notifications until `unpause`.
    Pause,
    /// Resume surfacing; flush held notifications to subscribers.
    Unpause,
    /// Session history snapshot (`history` feature).
    ListHistory {
        /// Only notifications still open.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        active_only: Option<bool>,
        /// Only this app's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        app_id: Option<String>,
        /// Only those received at or after this Unix time (seconds).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        since: Option<i64>,
    },
    /// Delete a history row; dismiss on FDN if still active (`history` feature).
    Remove {
        /// The notification.
        id: u32,
    },
    /// Report a pointer gesture; runs matching `[events]` hook or default policy.
    Input {
        /// The notification.
        id: u32,
        /// The gesture: `button_left`, `button_middle`, `button_right` or `touch`.
        event_kind: String,
    },
}

/// Daemon → consumer response. Tries `Err` variant first on deserialization.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Response {
    /// A refusal.
    Err(ErrResponse),
    /// An answer.
    Ok(OkResponse),
}

impl Response {
    /// An answer carrying `payload`.
    pub fn ok(payload: OkPayload) -> Self {
        Self::Ok(OkResponse { v: V, payload })
    }

    /// A refusal with `code` and `message`.
    pub fn err(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Err(ErrResponse {
            v: V,
            error: ErrorBody {
                code,
                message: message.into(),
            },
        })
    }
}

/// An answer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OkResponse {
    /// The protocol's version.
    pub v: u8,
    /// What it carries.
    #[serde(flatten)]
    pub payload: OkPayload,
}

/// A refusal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ErrResponse {
    /// The protocol's version.
    pub v: u8,
    /// Why.
    pub error: ErrorBody,
}

/// Successful response payloads, tagged by `"type"`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OkPayload {
    /// The answer to `ping`.
    Pong,
    /// Done.
    Ok,
    /// The active notifications.
    Items {
        /// Each, in the queue's order.
        items: Vec<MinimalNotification>,
    },
    /// The history's rows.
    History {
        /// The rows.
        rows: Vec<HistoryRow>,
    },
    /// A subscription's event.
    Event {
        /// The event.
        event: Event,
    },
}

/// Why a request was refused.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ErrorBody {
    /// The kind.
    pub code: ErrorCode,
    /// For people.
    pub message: String,
}

/// The kinds of refusal.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    /// No such notification or row.
    NotFound,
    /// A command this daemon can't serve: no reload configured, history off or not built.
    NotImplemented,
    /// A line that isn't a request, or arguments that don't fit.
    InvalidRequest,
}

/// Minimal active-notification snapshot for `update` / `list`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MinimalNotification {
    /// Its id.
    pub id: u32,
    /// The sending app.
    pub app_id: String,
    /// The summary.
    pub summary: String,
    /// The body.
    pub body: String,
    /// The urgency.
    pub urgency: Urgency,
    /// FDN's `expire_timeout`: `-1` the default, `0` never.
    pub timeout_ms: i32,
    /// The icon, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconRef>,
    /// Whether it has actions.
    pub has_actions: bool,
    /// When it arrived (Unix seconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<i64>,
    /// FDN `value` hint (progress percent, `0..=100`) — omitted when the sender
    /// didn't set it or set it outside that range.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<i32>,
    /// FDN `category` hint (e.g. `"email.arrived"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// FDN `desktop-entry` hint (desktop file id, without the `.desktop` suffix).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop_entry: Option<String>,
    /// Whether the daemon currently advertises the `body-markup` FDN capability
    /// (`[notifications].body_markup` in `notred.toml`) — when `true`, `body` may
    /// contain Pango markup the sender expects to be rendered, not escaped.
    #[serde(default)]
    pub body_markup: bool,
}

/// History log row for `list_history`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HistoryRow {
    /// The notification's id.
    pub id: u32,
    /// The sending app.
    pub app_id: String,
    /// The summary.
    pub summary: String,
    /// The body.
    pub body: String,
    /// The urgency.
    pub urgency: Urgency,
    /// FDN's `expire_timeout`: `-1` the default, `0` never.
    pub timeout_ms: i32,
    /// The icon, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<IconRef>,
    /// Whether it has actions.
    pub has_actions: bool,
    /// The actions' keys.
    pub action_keys: Vec<String>,
    /// When it arrived (Unix seconds).
    pub received_at: i64,
    /// Open or closed.
    pub state: HistoryState,
}

/// Whether a history row's notification is still open.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HistoryState {
    /// Still open.
    Active,
    /// Closed.
    Closed,
}

/// FDN's urgency levels.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Urgency {
    /// Low.
    Low,
    /// Normal.
    Normal,
    /// Critical.
    Critical,
}

/// A notification's icon.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum IconRef {
    /// An icon theme's name.
    Name {
        /// The name.
        name: String,
    },
    /// A file.
    Path {
        /// Its path.
        path: String,
    },
    /// Raw pixel data from the FDN `image-data` / `icon_data` hint — used by
    /// senders (chat apps showing a per-message avatar, etc.) that have no
    /// icon-theme name or on-disk file to reference.
    Raw {
        /// In pixels.
        width: i32,
        /// In pixels.
        height: i32,
        /// Bytes per row, including any padding (may exceed `width * channels`).
        rowstride: i32,
        /// Whether there's an alpha channel.
        has_alpha: bool,
        /// Bits per sample.
        bits_per_sample: i32,
        /// Channels per pixel.
        channels: i32,
        /// The pixels, row by row (base64 on the wire).
        #[serde(with = "base64_bytes")]
        data: Vec<u8>,
    },
}

/// Base64-encodes raw icon pixel bytes for JSON transport (`IconRef::Raw::data`).
mod base64_bytes {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        let encoded = base64_ng::encode(bytes).map_err(serde::ser::Error::custom)?;
        serializer.serialize_str(&encoded)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        let encoded = String::deserialize(deserializer)?;
        base64_ng::decode(&encoded).map_err(serde::de::Error::custom)
    }
}

/// Events pushed on `subscribe`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// The active notifications changed.
    Update {
        /// All of them, now.
        items: Vec<MinimalNotification>,
    },
    /// Daemon config changed; subscribers should refresh cached policy.
    Reload,
    /// History database mutated (insert, remove, close).
    HistoryChanged,
}

#[cfg(test)]
mod tests;
