use chrono::Local;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::{
    app::App,
    ui::theme::Theme,
};

/// Top header bar showing branding, market status, time, and day P&L
pub fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(35), // Branding
            Constraint::Percentage(30), // Market status
            Constraint::Percentage(35), // Time + P&L
        ])
        .split(area);

    // --- Left: Branding ---
    let brand = Paragraph::new(Line::from(vec![
        Span::styled("  ⚡ ", Style::default().fg(Theme::GOLD).add_modifier(Modifier::BOLD)),
        Span::styled("kite-tui", Style::default().fg(Theme::ACCENT).add_modifier(Modifier::BOLD)),
        Span::styled(
            format!("  {}", app.user_name),
            Style::default().fg(Theme::TEXT_SECONDARY),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Theme::BORDER))
            .style(Style::default().bg(Theme::BG_SECONDARY)),
    );
    frame.render_widget(brand, cols[0]);

    // --- Center: Market status ---
    let (status_icon, status_text, status_color) = if app.is_market_open {
        ("●", "MARKET OPEN", Theme::MARKET_OPEN)
    } else {
        ("●", "MARKET CLOSED", Theme::MARKET_CLOSED)
    };

    let market_status = Paragraph::new(Line::from(vec![
        Span::styled(status_icon, Style::default().fg(status_color)),
        Span::raw(" "),
        Span::styled(status_text, Style::default().fg(status_color).add_modifier(Modifier::BOLD)),
        Span::raw("  "),
        Span::styled("NSE/BSE", Style::default().fg(Theme::TEXT_SECONDARY)),
    ]))
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Theme::BORDER))
            .style(Style::default().bg(Theme::BG_SECONDARY)),
    );
    frame.render_widget(market_status, cols[1]);

    // --- Right: Time + Day P&L ---
    let now = Local::now().format("%H:%M:%S").to_string();
    let date = Local::now().format("%d %b %Y").to_string();
    let pnl = app.portfolio.day_pnl;
    let pnl_style = Theme::pnl_style(pnl);
    let pnl_sym = Theme::pnl_symbol(pnl);

    let right = Paragraph::new(Line::from(vec![
        Span::styled(format!(" {} ", date), Style::default().fg(Theme::TEXT_MUTED)),
        Span::styled(format!("{}  ", now), Style::default().fg(Theme::TEXT_SECONDARY)),
        Span::styled("Day P&L: ", Style::default().fg(Theme::TEXT_SECONDARY)),
        Span::styled(
            format!("{} ₹{:.2}", pnl_sym, pnl.abs()),
            pnl_style.add_modifier(Modifier::BOLD),
        ),
    ]))
    .alignment(Alignment::Right)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Theme::BORDER))
            .style(Style::default().bg(Theme::BG_SECONDARY)),
    );
    frame.render_widget(right, cols[2]);
}
