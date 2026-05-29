use ratatui::style::{Color, Modifier, Style};

/// Application color theme — GitHub dark palette with trading-specific colors
pub struct Theme;

impl Theme {
    // Background layers
    pub const BG_PRIMARY: Color = Color::Rgb(13, 17, 23);       // #0d1117
    pub const BG_SECONDARY: Color = Color::Rgb(22, 27, 34);     // #161b22
    pub const BG_TERTIARY: Color = Color::Rgb(33, 38, 45);      // #21262d
    pub const BG_SELECTED: Color = Color::Rgb(48, 54, 61);      // #30363d

    // Borders & separators
    pub const BORDER: Color = Color::Rgb(48, 54, 61);           // #30363d
    pub const BORDER_FOCUSED: Color = Color::Rgb(88, 166, 255); // #58a6ff

    // Text
    pub const TEXT_PRIMARY: Color = Color::Rgb(230, 237, 243);  // #e6edf3
    pub const TEXT_SECONDARY: Color = Color::Rgb(139, 148, 158);// #8b949e
    pub const TEXT_MUTED: Color = Color::Rgb(110, 118, 129);    // #6e7681

    // Trading colors
    pub const PROFIT: Color = Color::Rgb(63, 185, 80);          // #3fb950 green
    pub const LOSS: Color = Color::Rgb(248, 81, 73);            // #f85149 red
    pub const NEUTRAL: Color = Color::Rgb(139, 148, 158);       // #8b949e gray

    // Accent
    pub const ACCENT: Color = Color::Rgb(88, 166, 255);         // #58a6ff blue
    pub const ACCENT_DIM: Color = Color::Rgb(31, 111, 235);     // #1f6feb blue dim
    pub const GOLD: Color = Color::Rgb(210, 153, 34);           // #d29922 gold

    // Market status
    pub const MARKET_OPEN: Color = Color::Rgb(63, 185, 80);
    pub const MARKET_CLOSED: Color = Color::Rgb(248, 81, 73);

    // --- Style helpers ---

    pub fn profit_style() -> Style {
        Style::default().fg(Self::PROFIT)
    }

    pub fn loss_style() -> Style {
        Style::default().fg(Self::LOSS)
    }

    pub fn pnl_style(pnl: f64) -> Style {
        if pnl > 0.0 {
            Style::default().fg(Self::PROFIT)
        } else if pnl < 0.0 {
            Style::default().fg(Self::LOSS)
        } else {
            Style::default().fg(Self::NEUTRAL)
        }
    }

    pub fn pnl_symbol(pnl: f64) -> &'static str {
        if pnl > 0.0 { "▲" } else if pnl < 0.0 { "▼" } else { "─" }
    }

    pub fn selected_row_style() -> Style {
        Style::default()
            .bg(Self::BG_SELECTED)
            .fg(Self::TEXT_PRIMARY)
            .add_modifier(Modifier::BOLD)
    }

    pub fn header_style() -> Style {
        Style::default()
            .fg(Self::TEXT_SECONDARY)
            .add_modifier(Modifier::BOLD)
    }

    pub fn title_style() -> Style {
        Style::default()
            .fg(Self::ACCENT)
            .add_modifier(Modifier::BOLD)
    }

    pub fn border_style(focused: bool) -> Style {
        if focused {
            Style::default().fg(Self::BORDER_FOCUSED)
        } else {
            Style::default().fg(Self::BORDER)
        }
    }

    pub fn tab_selected_style() -> Style {
        Style::default()
            .fg(Self::ACCENT)
            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    }

    pub fn tab_unselected_style() -> Style {
        Style::default().fg(Self::TEXT_SECONDARY)
    }
}
