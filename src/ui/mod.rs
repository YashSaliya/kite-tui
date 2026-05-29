pub mod layout;
pub mod screens;
pub mod theme;
pub mod widgets;

use ratatui::Frame;

use crate::app::{App, state::AppScreen};

/// Root render function — dispatches to the correct screen based on app state
pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    match &app.screen {
        AppScreen::Loading => {
            screens::loading::render_loading(frame, area, app);
        }
        AppScreen::Dashboard => {
            screens::dashboard::render_dashboard(frame, area, app);
        }
        AppScreen::Error(msg) => {
            render_error(frame, area, msg);
        }
    }
}

fn render_error(frame: &mut Frame, area: ratatui::layout::Rect, msg: &str) {
    use ratatui::{
        layout::Alignment,
        style::Style,
        text::{Line, Span},
        widgets::{Block, Borders, Paragraph},
    };

    let popup = layout::centered_rect(60, 30, area);
    let content = vec![
        Line::from(""),
        Line::from(Span::styled(
            "  ✖  Error",
            Style::default()
                .fg(theme::Theme::LOSS)
                .add_modifier(ratatui::style::Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("  {}", msg),
            Style::default().fg(theme::Theme::TEXT_PRIMARY),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  Press [q] to quit",
            Style::default().fg(theme::Theme::TEXT_MUTED),
        )),
    ];

    let widget = Paragraph::new(content)
        .alignment(Alignment::Left)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme::Theme::LOSS))
                .style(Style::default().bg(theme::Theme::BG_SECONDARY)),
        );

    frame.render_widget(widget, popup);
}
