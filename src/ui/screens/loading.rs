use ratatui::{
    layout::{Alignment, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::{app::App, ui::{layout::centered_rect, theme::Theme}};

/// Animated loading/splash screen shown before the dashboard is ready
pub fn render_loading(frame: &mut Frame, area: Rect, app: &App) {
    // Dark background
    let bg = Block::default().style(Style::default().bg(Theme::BG_PRIMARY));
    frame.render_widget(bg, area);

    let popup = centered_rect(50, 40, area);

    // Spinner frames
    let spinner_frames = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let spinner = spinner_frames[(app.tick_count / 2) as usize % spinner_frames.len()];

    let status = app.status_message.as_deref().unwrap_or("Initializing...");

    let content = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("     ⚡ ", Style::default().fg(Theme::GOLD).add_modifier(Modifier::BOLD)),
            Span::styled(
                "kite-tui",
                Style::default()
                    .fg(Theme::ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "  Zerodha Trading Dashboard",
            Style::default().fg(Theme::TEXT_SECONDARY),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  ─────────────────────────────────",
            Style::default().fg(Theme::BORDER),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(format!("    {} ", spinner), Style::default().fg(Theme::ACCENT)),
            Span::styled(status, Style::default().fg(Theme::TEXT_PRIMARY)),
        ]),
        Line::from(""),
    ];

    let popup_widget = Paragraph::new(content)
        .alignment(Alignment::Left)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Theme::BORDER_FOCUSED))
                .style(Style::default().bg(Theme::BG_SECONDARY)),
        );

    frame.render_widget(popup_widget, popup);
}
