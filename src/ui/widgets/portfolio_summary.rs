use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Gauge, Paragraph, Row, Table},
    Frame,
};

use crate::{
    app::App,
    ui::theme::Theme,
};

/// Render the right-side portfolio summary panel
pub fn render_portfolio_summary(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(Line::from(vec![
            Span::raw(" "),
            Span::styled("📈  Portfolio", Theme::title_style()),
            Span::raw(" "),
        ]))
        .borders(Borders::ALL)
        .border_style(Theme::border_style(false))
        .style(Style::default().bg(Theme::BG_PRIMARY));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let p = &app.portfolio;


    // Vertical sections
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),  // Day P&L card
            Constraint::Length(5),  // Overall P&L card
            Constraint::Length(4),  // Progress bar (allocation)
            Constraint::Min(3),     // Details table
        ])
        .split(inner);

    // --- Day P&L card ---
    render_pnl_card(frame, sections[0], "Day P&L", p.day_pnl);

    // --- Overall P&L card ---
    render_pnl_card(frame, sections[1], "Total P&L", p.total_pnl);

    // --- Return % gauge ---
    let return_pct = if p.invested_value > 0.0 {
        ((p.current_value - p.invested_value) / p.invested_value * 100.0).clamp(-100.0, 100.0)
    } else {
        0.0
    };
    let gauge_ratio = ((return_pct + 100.0) / 200.0).clamp(0.0, 1.0);
    let gauge_color = if return_pct >= 0.0 { Theme::PROFIT } else { Theme::LOSS };

    let gauge = Gauge::default()
        .block(
            Block::default()
                .title(Span::styled(" Returns %", Style::default().fg(Theme::TEXT_SECONDARY)))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Theme::BORDER)),
        )
        .gauge_style(Style::default().fg(gauge_color).bg(Theme::BG_TERTIARY))
        .label(format!("{:+.2}%", return_pct))
        .ratio(gauge_ratio);
    frame.render_widget(gauge, sections[2]);

    // --- Details table ---
    let detail_rows = vec![
        Row::new(vec![
            Cell::from(" Invested").style(Style::default().fg(Theme::TEXT_SECONDARY)),
            Cell::from(format!("₹{:.2}", p.invested_value))
                .style(Style::default().fg(Theme::TEXT_PRIMARY)),
        ]),
        Row::new(vec![
            Cell::from(" Current").style(Style::default().fg(Theme::TEXT_SECONDARY)),
            Cell::from(format!("₹{:.2}", p.current_value))
                .style(Style::default().fg(Theme::ACCENT)),
        ]),
        Row::new(vec![
            Cell::from(" Holdings").style(Style::default().fg(Theme::TEXT_SECONDARY)),
            Cell::from(format!("₹{:.2}", p.holdings_value))
                .style(Style::default().fg(Theme::TEXT_PRIMARY)),
        ]),
        Row::new(vec![
            Cell::from(" Positions").style(Style::default().fg(Theme::TEXT_SECONDARY)),
            Cell::from(format!("{}", app.positions.len()))
                .style(Style::default().fg(Theme::TEXT_PRIMARY)),
        ]),
        Row::new(vec![
            Cell::from(" Holdings").style(Style::default().fg(Theme::TEXT_SECONDARY)),
            Cell::from(format!("{}", app.holdings.len()))
                .style(Style::default().fg(Theme::TEXT_PRIMARY)),
        ]),
    ];

    let details = Table::new(
        detail_rows,
        [Constraint::Percentage(50), Constraint::Percentage(50)],
    )
    .block(
        Block::default()
            .title(Span::styled(" Details", Style::default().fg(Theme::TEXT_SECONDARY)))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Theme::BORDER)),
    );

    frame.render_widget(details, sections[3]);
}

fn render_pnl_card(frame: &mut Frame, area: Rect, label: &str, pnl: f64) {
    let pnl_style = Theme::pnl_style(pnl).add_modifier(Modifier::BOLD);
    let sym = Theme::pnl_symbol(pnl);

    let text = vec![
        Line::from(Span::styled(
            format!(" {}", label),
            Style::default().fg(Theme::TEXT_SECONDARY),
        )),
        Line::from(vec![
            Span::styled(" ", Style::default()),
            Span::styled(sym, pnl_style),
            Span::styled(
                format!(" ₹{:.2}", pnl.abs()),
                pnl_style,
            ),
        ]),
        Line::from(Span::raw("")),
    ];

    let card = Paragraph::new(text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(if pnl >= 0.0 { Theme::PROFIT } else { Theme::LOSS })),
    );

    frame.render_widget(card, area);
}
