use ratatui::{
    layout::{Constraint, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Cell, Row, Table, TableState},
    Frame,
};

use crate::{
    app::{App, state::FocusedPanel},
    models::Holding,
    ui::theme::Theme,
};

/// Render the holdings table in the main panel
pub fn render_holdings(frame: &mut Frame, area: Rect, app: &App) {
    let focused = app.focused_panel == FocusedPanel::MainTable;

    let header_cells = [
        "SYMBOL", "QTY", "AVG PRICE", "LTP", "INVESTED", "CURR VALUE", "P&L", "P&L %",
        "DAY CHG",
    ]
    .iter()
    .map(|h| Cell::from(*h).style(Theme::header_style()));
    let header = Row::new(header_cells).height(1);

    let rows: Vec<Row> = app
        .holdings
        .iter()
        .enumerate()
        .map(|(i, h)| build_holding_row(h, i == app.selected_holding && focused))
        .collect();

    let widths = [
        Constraint::Length(12), // Symbol
        Constraint::Length(7),  // Qty
        Constraint::Length(10), // Avg price
        Constraint::Length(10), // LTP
        Constraint::Length(12), // Invested
        Constraint::Length(12), // Current value
        Constraint::Length(12), // P&L
        Constraint::Length(8),  // P&L %
        Constraint::Length(10), // Day change
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .title(Line::from(vec![
                    Span::raw(" "),
                    Span::styled("💼  Holdings", Theme::title_style()),
                    Span::styled(
                        format!("  ({} stocks)", app.holdings.len()),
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
    if !app.holdings.is_empty() {
        state.select(Some(app.selected_holding));
    }

    frame.render_stateful_widget(table, area, &mut state);

    if app.holdings.is_empty() {
        use ratatui::widgets::Paragraph;
        let msg = Paragraph::new(Line::from(vec![
            Span::styled("  No holdings found", Style::default().fg(Theme::TEXT_MUTED)),
        ]));
        let inner = ratatui::layout::Rect {
            x: area.x + 2,
            y: area.y + 3,
            width: area.width.saturating_sub(4),
            height: 1,
        };
        frame.render_widget(msg, inner);
    }
}

fn build_holding_row(h: &Holding, selected: bool) -> Row<'_> {
    let base_style = if selected {
        Theme::selected_row_style()
    } else {
        Style::default().fg(Theme::TEXT_PRIMARY)
    };
    let pnl_style = if selected {
        Theme::selected_row_style()
    } else {
        Theme::pnl_style(h.pnl)
    };
    let day_style = if selected {
        Theme::selected_row_style()
    } else {
        Theme::pnl_style(h.day_change)
    };

    Row::new(vec![
        Cell::from(h.tradingsymbol.clone())
            .style(base_style.add_modifier(Modifier::BOLD)),
        Cell::from(h.quantity.to_string()).style(base_style),
        Cell::from(format!("{:.2}", h.average_price)).style(base_style),
        Cell::from(format!("{:.2}", h.last_price))
            .style(Style::default().fg(Theme::ACCENT)),
        Cell::from(format!("{:.2}", h.invested_value())).style(base_style),
        Cell::from(format!("{:.2}", h.current_value())).style(base_style),
        Cell::from(format!(
            "{} {:.2}",
            Theme::pnl_symbol(h.pnl),
            h.pnl.abs()
        ))
        .style(pnl_style),
        Cell::from(format!("{:.2}%", h.pnl_percent().abs())).style(pnl_style),
        Cell::from(format!(
            "{} {:.2}%",
            Theme::pnl_symbol(h.day_change),
            h.day_change_percentage.abs()
        ))
        .style(day_style),
    ])
    .height(1)
}
