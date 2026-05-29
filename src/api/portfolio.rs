use anyhow::Result;
use tracing::info;

use super::KiteClient;
use crate::models::{Holding, position::PositionsResponse};

impl KiteClient {
    /// Fetch all open positions (net + day)
    pub async fn get_positions(&self) -> Result<PositionsResponse> {
        info!("Fetching positions from Kite API");
        self.get("/portfolio/positions").await
    }

    /// Fetch all long-term holdings
    pub async fn get_holdings(&self) -> Result<Vec<Holding>> {
        info!("Fetching holdings from Kite API");
        self.get("/portfolio/holdings").await
    }
}
