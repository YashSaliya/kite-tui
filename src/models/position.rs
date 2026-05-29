use serde::{Deserialize, Serialize};

/// Represents an open trading position (intraday or carry-forward)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Position {
    pub tradingsymbol: String,
    pub exchange: String,
    pub instrument_token: u64,
    pub product: String,
    pub quantity: i64,
    pub overnight_quantity: i64,
    pub multiplier: f64,
    pub average_price: f64,
    pub close_price: f64,
    pub last_price: f64,
    pub value: f64,
    pub pnl: f64,
    pub m2m: f64,
    pub unrealised: f64,
    pub realised: f64,
    pub buy_quantity: i64,
    pub buy_price: f64,
    pub buy_value: f64,
    pub sell_quantity: i64,
    pub sell_price: f64,
    pub sell_value: f64,
    pub day_buy_quantity: i64,
    pub day_buy_price: f64,
    pub day_buy_value: f64,
    pub day_sell_quantity: i64,
    pub day_sell_price: f64,
    pub day_sell_value: f64,
}

impl Position {
    /// P&L as a percentage of invested value
    pub fn pnl_percent(&self) -> f64 {
        if self.average_price == 0.0 || self.quantity == 0 {
            return 0.0;
        }
        let invested = self.average_price * self.quantity.unsigned_abs() as f64;
        if invested == 0.0 {
            return 0.0;
        }
        (self.pnl / invested) * 100.0
    }

    /// Current market value
    pub fn current_value(&self) -> f64 {
        self.last_price * self.quantity.unsigned_abs() as f64
    }

    /// Is this a long position?
    pub fn is_long(&self) -> bool {
        self.quantity > 0
    }

    /// Day P&L change
    pub fn day_change(&self) -> f64 {
        self.last_price - self.close_price
    }

    /// Day P&L change percent
    pub fn day_change_percent(&self) -> f64 {
        if self.close_price == 0.0 {
            return 0.0;
        }
        ((self.last_price - self.close_price) / self.close_price) * 100.0
    }
}

/// Discriminates between net positions and day positions
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PositionType {
    #[default]
    Net,
    Day,
}

/// Kite API wraps positions in a {net: [], day: []} object
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PositionsResponse {
    pub net: Vec<Position>,
    pub day: Vec<Position>,
}
