use libnotred::wire::{HistoryRow, HistoryState, Urgency};

/// `active` or `closed`.
pub fn state_label(row: &HistoryRow) -> &'static str {
    match row.state {
        HistoryState::Active => "active",
        HistoryState::Closed => "closed",
    }
}

/// `low`, `normal` or `critical`.
pub fn urgency_label(row: &HistoryRow) -> &'static str {
    match row.urgency {
        Urgency::Low => "low",
        Urgency::Normal => "normal",
        Urgency::Critical => "critical",
    }
}
