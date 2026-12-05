use notred_tui_ui::atoms::{marker, truncate};
use notred_tui_ui::molecules::list;
use notred_tui_ui::tokens::{Role, style};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::ListItem;

use crate::app::App;
use crate::ui::util::state_label;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let items = app.rows.iter().enumerate().map(|(i, row)| {
        let line = format!(
            "{} {:>4}  {:<16}  {:<8}  {}",
            marker(i == app.selected),
            row.id,
            truncate(&row.app_id, 16),
            state_label(row),
            truncate(&row.summary, 40),
        );
        list::row(line, i == app.selected)
    });

    let heading = style(Role::Heading);
    let header = ListItem::new(Line::from(vec![
        Span::styled("     ID  ", heading),
        Span::styled("APP             ", heading),
        Span::styled("STATE   ", heading),
        Span::styled("SUMMARY", heading),
    ]));
    let mut all_items = vec![header];
    all_items.extend(items);

    list::render(frame, area, " History ".into(), all_items);
}
