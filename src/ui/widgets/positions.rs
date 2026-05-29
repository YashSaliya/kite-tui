use ratatui::{
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Row, Table, TableState},
    Frame,
};

use crate::{
    app::{App, state::FocusedPanel},
    models::Position,
    ui::theme::Theme,
};

/// Render the positions table in the main panel
pub fn render_positions(frame: &mut Frame, area: Rect, app: &App) {
    let focused = app.focused_panel == FocusedPanel::MainTable;

    let header_cells = [
        "SYMBOL", "EXG", "PROD", "QTY", "AVG PRICE", "LTP", "P&L", "P&L %", "DAY P&L",
    ]
    .iter()
    .map(|h| Cell::from(*h).style(Theme::header_style()));
    let header = Row::new(header_cells).height(1).bottom_margin(0);

    let rows: Vec<Row> = app
        .positions
        .iter()
        .enumerate()
        .map(|(i, pos)| build_position_row(pos, i == app.selected_position && focused))
        .collect();

    let widths = [
        Constraint::Length(12), // Symbol
        Constraint::Length(5),  // Exchange
        Constraint::Length(6),  // Product
        Constraint::Length(7),  // Qty
        Constraint::Length(10), // Avg price
        Constraint::Length(10), // LTP
        Constraint::Length(12), // P&L
        Constraint::Length(8),  // P&L %
        Constraint::Length(12), // Day P&L
    ];


    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .title(Line::from(vec![
                    Span::raw(" "),
                    Span::styled("📊  Positions", Theme::title_style()),
                    Span::styled(
                        format!("  ({} open)", app.positions.len()),
                        Style::default().fg(Theme::TEXT_MUTED),
                    ),
                    Span::raw(" "),
                ]))
                .borders(Borders::ALL)
                .border_type(if focused { BorderType::Thick } else { BorderType::Plain })
                .border_style(Theme::border_style(focused))
                .style(Style::default().bg(Theme::BG_PRIMARY)),
        )
        .column_spacing(1)
        .row_highlight_style(Theme::selected_row_style());

    let mut state = TableState::default();
    if !app.positions.is_empty() {
        state.select(Some(app.selected_position));
    }

    frame.render_stateful_widget(table, area, &mut state);

    // Show empty state message
    if app.positions.is_empty() {
        use ratatui::widgets::Paragraph;
        let msg = Paragraph::new(Line::from(vec![
            Span::styled("  No open positions today", Style::default().fg(Theme::TEXT_MUTED)),
        ]));
        // Render message a few lines down from the header
        let inner = ratatui::layout::Rect {
            x: area.x + 2,
            y: area.y + 3,
            width: area.width.saturating_sub(4),
            height: 1,
        };
        frame.render_widget(msg, inner);
    }
}

fn build_position_row(pos: &Position, selected: bool) -> Row<'_> {
    let base_style = if selected {
        Theme::selected_row_style()
    } else {
        Style::default().fg(Theme::TEXT_PRIMARY)
    };

    let pnl_style = if selected {
        Theme::selected_row_style()
    } else {
        Theme::pnl_style(pos.pnl)
    };
    let day_pnl_style = if selected {
        Theme::selected_row_style()
    } else {
        Theme::pnl_style(pos.m2m)
    };

    let qty_str = if pos.quantity > 0 {
        format!("+{}", pos.quantity)
    } else {
        pos.quantity.to_string()
    };

    let pnl_str = format!(
        "{} {:.2}",
        Theme::pnl_symbol(pos.pnl),
        pos.pnl.abs()
    );
    let pnl_pct_str = format!("{:.2}%", pos.pnl_percent().abs());
    let day_pnl_str = format!(
        "{} {:.2}",
        Theme::pnl_symbol(pos.m2m),
        pos.m2m.abs()
    );

    Row::new(vec![
        Cell::from(pos.tradingsymbol.clone()).style(
            base_style.add_modifier(Modifier::BOLD)
        ),
        Cell::from(pos.exchange.clone()).style(
            Style::default().fg(Theme::TEXT_MUTED)
        ),
        Cell::from(pos.product.clone()).style(
            Style::default().fg(Theme::TEXT_SECONDARY)
        ),
        Cell::from(qty_str).style(base_style),
        Cell::from(format!("{:.2}", pos.average_price)).style(base_style),
        Cell::from(format!("{:.2}", pos.last_price)).style(
            Style::default().fg(Theme::ACCENT)
        ),
        Cell::from(pnl_str).style(pnl_style),
        Cell::from(pnl_pct_str).style(pnl_style),
        Cell::from(day_pnl_str).style(day_pnl_style),
    ])
    .height(1)
}
