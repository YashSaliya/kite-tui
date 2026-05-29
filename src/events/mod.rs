pub mod handler;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};

use crate::models::{Holding, Position, quote::Tick};

/// All events that can flow through the application's event loop
#[derive(Debug, Clone)]
pub enum AppEvent {
    /// Periodic tick for animations/UI refresh
    Tick,
    /// Terminal keyboard input
    Key(KeyEvent),
    /// Terminal mouse input
    Mouse(MouseEvent),
    /// Terminal was resized
    Resize(u16, u16),
    /// Positions data refreshed from Kite API
    PositionsUpdated(Vec<Position>),
    /// Holdings data refreshed from Kite API
    HoldingsUpdated(Vec<Holding>),
    /// Live tick data from Kite WebSocket ticker
    TickerUpdate(Vec<Tick>),
    /// A background task encountered an error
    Error(String),
    /// App should quit
    Quit,
}

/// High-level user actions derived from key events
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Quit,
    NavigateUp,
    NavigateDown,
    NavigateLeft,
    NavigateRight,
    SwitchTab(usize),
    ToggleFocus,
    Refresh,
    Logout,
    None,
}

/// Map a keyboard event to a high-level Action
pub fn key_to_action(key: KeyEvent) -> Action {
    match key.code {
        KeyCode::Char('q') | KeyCode::Char('Q') => Action::Quit,
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Action::Quit,
        KeyCode::Up | KeyCode::Char('k') => Action::NavigateUp,
        KeyCode::Down | KeyCode::Char('j') => Action::NavigateDown,
        KeyCode::Left | KeyCode::Char('h') => Action::NavigateLeft,
        KeyCode::Right | KeyCode::Char('l') => Action::NavigateRight,
        KeyCode::Tab => Action::ToggleFocus,
        KeyCode::Char('r') | KeyCode::Char('R') => Action::Refresh,
        KeyCode::Char('1') => Action::SwitchTab(0),
        KeyCode::Char('2') => Action::SwitchTab(1),
        KeyCode::Char('3') => Action::SwitchTab(2),
        _ => Action::None,
    }
}
