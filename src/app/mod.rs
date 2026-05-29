use chrono::{DateTime, Datelike, Local, Timelike};

use crate::{
    app::state::{ActiveTab, AppScreen, FocusedPanel},
    config::Settings,
    events::{key_to_action, Action, AppEvent},
    models::{
        Holding, Position,
        quote::WatchlistItem,
    },
};

pub mod state;

/// Portfolio summary computed from live data
#[derive(Debug, Clone, Default)]
pub struct PortfolioSummary {
    pub day_pnl: f64,
    pub total_pnl: f64,
    pub invested_value: f64,
    pub current_value: f64,
    pub holdings_value: f64,
}

/// Central application state — single source of truth
pub struct App {
    pub screen: AppScreen,
    pub active_tab: ActiveTab,
    pub focused_panel: FocusedPanel,

    // Data
    pub positions: Vec<Position>,
    pub holdings: Vec<Holding>,
    pub watchlist: Vec<WatchlistItem>,
    pub portfolio: PortfolioSummary,

    // Selection cursors
    pub selected_position: usize,
    pub selected_holding: usize,
    pub selected_watchlist: usize,

    // Status
    pub status_message: Option<String>,
    pub last_update: Option<DateTime<Local>>,
    pub is_market_open: bool,

    // Tick counter for animations
    pub tick_count: u64,

    // Settings reference
    pub user_name: String,
    pub refresh_interval_secs: u64,
}

impl App {
    pub fn new(settings: &Settings) -> Self {
        let watchlist = settings
            .watchlist
            .instruments
            .iter()
            .map(|i| WatchlistItem::new(i.token, i.symbol.clone(), i.exchange.clone()))
            .collect();

        Self {
            screen: AppScreen::Loading,
            active_tab: ActiveTab::Positions,
            focused_panel: FocusedPanel::MainTable,
            positions: vec![],
            holdings: vec![],
            watchlist,
            portfolio: PortfolioSummary::default(),
            selected_position: 0,
            selected_holding: 0,
            selected_watchlist: 0,
            status_message: Some("Connecting to Kite...".to_string()),
            last_update: None,
            is_market_open: false,
            tick_count: 0,
            user_name: String::new(),
            refresh_interval_secs: settings.app.refresh_interval_secs,
        }
    }

    /// Main event handler — update state based on incoming event.
    /// Returns true if the app should quit.
    pub fn update(&mut self, event: AppEvent) -> bool {
        match event {
            AppEvent::Tick => {
                self.tick_count = self.tick_count.wrapping_add(1);
                // Clear flash state on ticks
                if self.tick_count % 2 == 0 {
                    for item in &mut self.watchlist {
                        item.is_flashing = false;
                    }
                }
                self.update_market_hours();
            }

            AppEvent::Key(key) => {
                let action = key_to_action(key);
                match action {
                    Action::Quit => return true,
                    Action::NavigateUp => self.navigate_up(),
                    Action::NavigateDown => self.navigate_down(),
                    Action::SwitchTab(i) => {
                        self.active_tab = ActiveTab::from_index(i);
                    }
                    Action::ToggleFocus => {
                        self.focused_panel = self.focused_panel.next();
                    }
                    Action::Refresh => {
                        self.status_message = Some("Refreshing...".to_string());
                    }
                    _ => {}
                }
            }

            AppEvent::PositionsUpdated(positions) => {
                self.positions = positions;
                // Clamp selection
                if self.selected_position >= self.positions.len() && !self.positions.is_empty() {
                    self.selected_position = self.positions.len() - 1;
                }
                self.recompute_portfolio();
                self.last_update = Some(Local::now());
                self.status_message = None;
                if self.screen == AppScreen::Loading {
                    self.screen = AppScreen::Dashboard;
                }
            }

            AppEvent::HoldingsUpdated(holdings) => {
                self.holdings = holdings;
                if self.selected_holding >= self.holdings.len() && !self.holdings.is_empty() {
                    self.selected_holding = self.holdings.len() - 1;
                }
                self.recompute_portfolio();
            }

            AppEvent::TickerUpdate(ticks) => {
                for tick in &ticks {
                    for item in &mut self.watchlist {
                        if item.token == tick.instrument_token {
                            item.update_from_tick(tick);
                        }
                    }
                    // Also update last_price in positions
                    for pos in &mut self.positions {
                        if pos.instrument_token == tick.instrument_token as u64 {
                            pos.last_price = tick.last_price;
                            pos.pnl = (tick.last_price - pos.average_price)
                                * pos.quantity.unsigned_abs() as f64;
                        }
                    }
                }
                self.recompute_portfolio();
            }

            AppEvent::Error(msg) => {
                self.status_message = Some(format!("⚠ {}", msg));
            }

            AppEvent::Quit => return true,

            AppEvent::Mouse(_) | AppEvent::Resize(_, _) => {}
        }

        false
    }

    /// Move selection cursor up in the focused panel
    fn navigate_up(&mut self) {
        match self.focused_panel {
            FocusedPanel::Watchlist => {
                if self.selected_watchlist > 0 {
                    self.selected_watchlist -= 1;
                }
            }
            FocusedPanel::MainTable => match self.active_tab {
                ActiveTab::Positions => {
                    if self.selected_position > 0 {
                        self.selected_position -= 1;
                    }
                }
                ActiveTab::Holdings => {
                    if self.selected_holding > 0 {
                        self.selected_holding -= 1;
                    }
                }
            },
            FocusedPanel::Summary => {}
        }
    }

    /// Move selection cursor down in the focused panel
    fn navigate_down(&mut self) {
        match self.focused_panel {
            FocusedPanel::Watchlist => {
                if self.selected_watchlist + 1 < self.watchlist.len() {
                    self.selected_watchlist += 1;
                }
            }
            FocusedPanel::MainTable => match self.active_tab {
                ActiveTab::Positions => {
                    if self.selected_position + 1 < self.positions.len() {
                        self.selected_position += 1;
                    }
                }
                ActiveTab::Holdings => {
                    if self.selected_holding + 1 < self.holdings.len() {
                        self.selected_holding += 1;
                    }
                }
            },
            FocusedPanel::Summary => {}
        }
    }

    /// Recompute portfolio summary from current data
    fn recompute_portfolio(&mut self) {
        let day_pnl: f64 = self.positions.iter().map(|p| p.m2m).sum();
        let pos_pnl: f64 = self.positions.iter().map(|p| p.pnl).sum();
        let holdings_pnl: f64 = self.holdings.iter().map(|h| h.pnl).sum();
        let holdings_value: f64 = self.holdings.iter().map(|h| h.current_value()).sum();
        let holdings_invested: f64 = self.holdings.iter().map(|h| h.invested_value()).sum();
        let pos_invested: f64 = self
            .positions
            .iter()
            .map(|p| p.average_price * p.quantity.unsigned_abs() as f64)
            .sum();
        let pos_value: f64 = self
            .positions
            .iter()
            .map(|p| p.last_price * p.quantity.unsigned_abs() as f64)
            .sum();

        self.portfolio = PortfolioSummary {
            day_pnl,
            total_pnl: pos_pnl + holdings_pnl,
            invested_value: pos_invested + holdings_invested,
            current_value: pos_value + holdings_value,
            holdings_value,
        };
    }

    /// Determine if the market is currently open (NSE: 9:15 AM – 3:30 PM IST)
    fn update_market_hours(&mut self) {
        let now = Local::now();
        let hour = now.hour();
        let minute = now.minute();
        let weekday = now.weekday();

        use chrono::Weekday;
        let is_weekday = matches!(
            weekday,
            Weekday::Mon | Weekday::Tue | Weekday::Wed | Weekday::Thu | Weekday::Fri
        );

        let after_open = (hour == 9 && minute >= 15) || hour > 9;
        let before_close = hour < 15 || (hour == 15 && minute <= 30);

        self.is_market_open = is_weekday && after_open && before_close;
    }
}
