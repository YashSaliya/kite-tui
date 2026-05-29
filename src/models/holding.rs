use serde::{Deserialize, Serialize};

/// Represents a long-term equity delivery holding
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Holding {
    pub tradingsymbol: String,
    pub exchange: String,
    pub instrument_token: u64,
    pub isin: String,
    pub product: String,
    pub price: f64,
    pub quantity: i64,
    pub used_quantity: i64,
    pub t1_quantity: i64,
    pub realised_quantity: i64,
    pub authorised_quantity: i64,
    pub opening_quantity: i64,
    pub collateral_quantity: i64,
    pub collateral_type: String,
    pub discrepancy: bool,
    pub average_price: f64,
    pub last_price: f64,
    pub close_price: f64,
    pub pnl: f64,
    pub day_change: f64,
    pub day_change_percentage: f64,
}

impl Holding {
    /// Total invested value
    pub fn invested_value(&self) -> f64 {
        self.average_price * self.quantity as f64
    }

    /// Current market value
    pub fn current_value(&self) -> f64 {
        self.last_price * self.quantity as f64
    }

    /// P&L as a percentage of invested value
    pub fn pnl_percent(&self) -> f64 {
        let invested = self.invested_value();
        if invested == 0.0 {
            return 0.0;
        }
        (self.pnl / invested) * 100.0
    }
}
