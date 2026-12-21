//! Server-side notification model types.

use crate::wire::{IconRef, MinimalNotification, Urgency};

/// A notification held in the active queue.
#[derive(Debug, Clone)]
pub struct Notification {
    /// Its id (FDN's).
    pub id: u32,
    /// From FDN `Notify`: use to replace an existing notification (0 = new).
    pub replaces_id: u32,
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
    pub icon: Option<IconRef>,
    /// The actions' keys.
    pub action_keys: Vec<String>,
    /// Whether it has actions.
    pub has_actions: bool,
    /// Unix timestamp (seconds) when the notification arrived.
    pub timestamp: i64,
    /// FDN `value` hint (progress percent, `0..=100`); `None` when unset or
    /// out of range.
    pub value: Option<i32>,
    /// FDN `category` hint (e.g. `"email.arrived"`).
    pub category: Option<String>,
    /// FDN `desktop-entry` hint (desktop file id, without `.desktop`).
    pub desktop_entry: Option<String>,
    /// Snapshot of `[notifications].body_markup` at ingestion time — whether
    /// `body` should be treated as Pango markup by subscribers.
    pub body_markup: bool,
    /// FDN `resident` hint: stay open after an action is invoked, until the
    /// user or the sender closes it.
    pub resident: bool,
}

impl Notification {
    /// Its shape on the wire.
    pub fn to_minimal(&self) -> MinimalNotification {
        MinimalNotification {
            id: self.id,
            app_id: self.app_id.clone(),
            summary: self.summary.clone(),
            body: self.body.clone(),
            urgency: self.urgency,
            timeout_ms: self.timeout_ms,
            icon: self.icon.clone(),
            has_actions: self.has_actions,
            timestamp: Some(self.timestamp),
            value: self.value,
            category: self.category.clone(),
            desktop_entry: self.desktop_entry.clone(),
            body_markup: self.body_markup,
        }
    }
}

/// FDN `NotificationClosed` reason codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum CloseReason {
    /// It timed out.
    Expired = 1,
    /// The user dismissed it.
    DismissedByUser = 2,
    /// `CloseNotification` closed it.
    ClosedByCall = 3,
    /// Anything else.
    Undefined = 4,
}

impl From<CloseReason> for u32 {
    fn from(r: CloseReason) -> Self {
        r as u32
    }
}

#[cfg(test)]
mod tests;
