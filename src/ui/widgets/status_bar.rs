use ratatui::{
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::{app::App, ui::theme::Theme};

/// Bottom status/help bar
pub fn render_status_bar(frame: &mut Frame, area: Rect, app: &App) {
    let keybind_style = Style::default().fg(Theme::ACCENT);
    let desc_style = Style::default().fg(Theme::TEXT_MUTED);
    let sep = Span::styled("  │  ", Style::default().fg(Theme::BORDER));

    let mut spans = vec![
        Span::styled("[q]", keybind_style),
        Span::styled("quit", desc_style),
        sep.clone(),
        Span::styled("[1]", keybind_style),
        Span::styled("positions", desc_style),
        sep.clone(),
        Span::styled("[2]", keybind_style),
        Span::styled("holdings", desc_style),
        sep.clone(),
        Span::styled("[tab]", keybind_style),
        Span::styled("focus", desc_style),
        sep.clone(),
        Span::styled("[↑↓/jk]", keybind_style),
        Span::styled("navigate", desc_style),
        sep.clone(),
        Span::styled("[r]", keybind_style),
        Span::styled("refresh", desc_style),
    ];

    // Status message (right-aligned overlay effect)
    if let Some(ref msg) = app.status_message {
        spans.push(sep.clone());
        spans.push(Span::styled(msg.clone(), Style::default().fg(Theme::GOLD)));
    }

    // Last update time
    if let Some(ref ts) = app.last_update {
        spans.push(sep.clone());
        spans.push(Span::styled(
            format!("updated {}", ts.format("%H:%M:%S")),
            Style::default().fg(Theme::TEXT_MUTED),
        ));
    }

    let line = Line::from(spans);
    let bar = Paragraph::new(line).style(Style::default().bg(Theme::BG_SECONDARY));
    frame.render_widget(bar, area);
}
