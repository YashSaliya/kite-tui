use ratatui::{
    layout::Rect,
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState},
    Frame,
};

use crate::{
    app::{App, state::FocusedPanel},
    models::quote::{TickDirection, WatchlistItem},
    ui::theme::Theme,
};

/// Render the left-side watchlist panel with live prices and tick indicators
pub fn render_watchlist(frame: &mut Frame, area: Rect, app: &App) {
    let focused = app.focused_panel == FocusedPanel::Watchlist;

    let items: Vec<ListItem> = app
        .watchlist
        .iter()
        .map(|item| build_watchlist_item(item))
        .collect();

    let block = Block::default()
        .title(Line::from(vec![
            Span::raw(" "),
            Span::styled("👁  Watchlist", Theme::title_style()),
            Span::raw(" "),
        ]))
        .borders(Borders::ALL)
        .border_type(if focused { BorderType::Thick } else { BorderType::Plain })
        .border_style(Theme::border_style(focused))
        .style(Style::default().bg(Theme::BG_PRIMARY));

    let list = List::new(items)
        .block(block)
        .highlight_style(Theme::selected_row_style())
        .highlight_symbol("▶ ");

    let mut state = ListState::default();
    state.select(Some(app.selected_watchlist));

    frame.render_stateful_widget(list, area, &mut state);
}

fn build_watchlist_item(item: &WatchlistItem) -> ListItem<'_> {
    let (arrow, arrow_color) = match item.tick_direction {
        TickDirection::Up => ("▲", Theme::PROFIT),
        TickDirection::Down => ("▼", Theme::LOSS),
        TickDirection::Neutral => ("─", Theme::NEUTRAL),
    };

    let pct_color = if item.change_percent >= 0.0 { Theme::PROFIT } else { Theme::LOSS };
    let flash_style = if item.is_flashing {
        Style::default().fg(Theme::ACCENT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Theme::TEXT_PRIMARY)
    };

    ListItem::new(vec![
        // Row 1: Symbol + exchange tag
        Line::from(vec![
            Span::styled(
                format!(" {:<12}", item.symbol),
                Style::default()
                    .fg(Theme::TEXT_PRIMARY)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{}", item.exchange),
                Style::default().fg(Theme::TEXT_MUTED),
            ),
        ]),
        // Row 2: Price + change
        Line::from(vec![
            Span::styled("  ", Style::default()),
            Span::styled(
                format!("{:.2}", item.last_price),
                flash_style,
            ),
            Span::styled(" ", Style::default()),
            Span::styled(arrow, Style::default().fg(arrow_color)),
            Span::styled(
                format!(" {:.2}%", item.change_percent.abs()),
                Style::default().fg(pct_color),
            ),
        ]),
        // Row 3: Separator
        Line::from(Span::styled(
            "  ─────────────────",
            Style::default().fg(Theme::BORDER),
        )),
    ])
}
