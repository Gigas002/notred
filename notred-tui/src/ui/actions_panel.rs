use notred_tui_ui::atoms::{marker, truncate};
use notred_tui_ui::molecules::list;
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::app::App;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let Some((row, selected)) = app.action_menu() else {
        return;
    };
    let keys = if row.action_keys.is_empty() {
        vec!["default".to_string()]
    } else {
        row.action_keys.clone()
    };
    let items = keys
        .iter()
        .enumerate()
        .map(|(i, key)| list::row(format!("{} {key}", marker(i == selected)), i == selected))
        .collect();
    let title = format!(" Actions — #{} {} ", row.id, truncate(&row.summary, 30));
    list::render(frame, area, title, items);
}
