use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Tabs},
    Frame,
};

use crate::{
    app::{App, state::ActiveTab},
    ui::{
        layout::DashboardLayout,
        theme::Theme,
        widgets::{
            header::render_header,
            holdings::render_holdings,
            portfolio_summary::render_portfolio_summary,
            positions::render_positions,
            status_bar::render_status_bar,
            watchlist::render_watchlist,
        },
    },
};

/// Render the full dashboard: header + 3-column layout + status bar
pub fn render_dashboard(frame: &mut Frame, area: Rect, app: &App) {
    let layout = DashboardLayout::new(area);

    // Header
    render_header(frame, layout.header, app);

    // Watchlist panel
    render_watchlist(frame, layout.watchlist, app);

    // Main panel: tabs + content
    render_main_panel(frame, layout.main_panel, app);

    // Portfolio summary panel
    render_portfolio_summary(frame, layout.summary, app);

    // Status bar
    render_status_bar(frame, layout.status_bar, app);
}

fn render_main_panel(frame: &mut Frame, area: Rect, app: &App) {
    use ratatui::layout::{Constraint, Direction, Layout};

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Tab bar
            Constraint::Min(5),    // Content
        ])
        .split(area);

    // Tab bar
    let tab_titles = vec![
        Line::from(vec![
            Span::styled("1 ", Style::default().fg(Theme::TEXT_MUTED)),
            Span::styled("Positions", Style::default()),
        ]),
        Line::from(vec![
            Span::styled("2 ", Style::default().fg(Theme::TEXT_MUTED)),
            Span::styled("Holdings", Style::default()),
        ]),
    ];

    let tabs = Tabs::new(tab_titles)
        .select(app.active_tab.index())
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Theme::BORDER))
                .style(Style::default().bg(Theme::BG_SECONDARY)),
        )
        .highlight_style(
            Style::default()
                .fg(Theme::ACCENT)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )
        .divider(Span::styled(" │ ", Style::default().fg(Theme::BORDER)));

    frame.render_widget(tabs, chunks[0]);

    // Content
    match app.active_tab {
        ActiveTab::Positions => render_positions(frame, chunks[1], app),
        ActiveTab::Holdings => render_holdings(frame, chunks[1], app),
    }
}
