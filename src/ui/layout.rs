use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
};

/// Split the terminal into the main sections
pub struct DashboardLayout {
    pub header: Rect,
    pub watchlist: Rect,
    pub main_panel: Rect,
    pub summary: Rect,
    pub status_bar: Rect,
}

impl DashboardLayout {
    pub fn new(area: Rect) -> Self {
        // Vertical split: header | body | status_bar
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),  // Header
                Constraint::Min(10),    // Body
                Constraint::Length(1),  // Status bar
            ])
            .split(area);

        let header = rows[0];
        let body = rows[1];
        let status_bar = rows[2];

        // Horizontal split of body: watchlist | main | summary
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage(22), // Watchlist
                Constraint::Percentage(54), // Main panel (positions/holdings)
                Constraint::Percentage(24), // Portfolio summary
            ])
            .split(body);

        Self {
            header,
            watchlist: cols[0],
            main_panel: cols[1],
            summary: cols[2],
            status_bar,
        }
    }
}

/// Split the loading screen into a centered box
pub fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(layout[1])[1]
}
