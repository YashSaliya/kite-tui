/// The top-level screen the app is currently displaying
#[derive(Debug, Clone, PartialEq, Default)]
pub enum AppScreen {
    /// Initial loading/spinner screen
    #[default]
    Loading,
    /// Main trading dashboard
    Dashboard,
    /// Error screen with message
    Error(String),
}

/// Which tab is active in the main panel
#[derive(Debug, Clone, PartialEq, Default, Copy)]
pub enum ActiveTab {
    #[default]
    Positions,
    Holdings,
}

impl ActiveTab {
    pub fn index(&self) -> usize {
        match self {
            ActiveTab::Positions => 0,
            ActiveTab::Holdings => 1,
        }
    }

    pub fn from_index(i: usize) -> Self {
        match i {
            0 => ActiveTab::Positions,
            1 => ActiveTab::Holdings,
            _ => ActiveTab::Positions,
        }
    }
}

/// Which UI panel currently has keyboard focus
#[derive(Debug, Clone, PartialEq, Default)]
pub enum FocusedPanel {
    #[default]
    Watchlist,
    MainTable,
    Summary,
}

impl FocusedPanel {
    pub fn next(&self) -> Self {
        match self {
            FocusedPanel::Watchlist => FocusedPanel::MainTable,
            FocusedPanel::MainTable => FocusedPanel::Summary,
            FocusedPanel::Summary => FocusedPanel::Watchlist,
        }
    }
}
