use libnotred::wire::{HistoryRow, HistoryState, Urgency};

pub fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!(
            "{}…",
            s.chars().take(max.saturating_sub(1)).collect::<String>()
        )
    }
}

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
