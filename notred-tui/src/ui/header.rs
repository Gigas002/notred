use notred_tui_ui::molecules::panel::panel;
use notred_tui_ui::tokens::{Role, style};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::app::App;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let title = format!(" notred-tui — {} notification(s) ", app.rows.len());
    let block = panel(title).style(style(Role::Frame));
    let status = if app.status.is_empty() || app.status == "__quit__" {
        Line::from(" connected via notredctl ")
    } else {
        Line::from(format!(" {} ", app.status))
    };
    frame.render_widget(Paragraph::new(status).block(block), area);
}
