use std::collections::HashMap;

use anyhow::Result;
use tracing::info;

use super::KiteClient;
use crate::models::quote::Quote;

impl KiteClient {
    /// Fetch live quotes for a list of instruments
    /// instruments should be formatted as "NSE:INFY", "BSE:RELIANCE", etc.
    pub async fn get_quotes(&self, instruments: &[String]) -> Result<HashMap<String, Quote>> {
        if instruments.is_empty() {
            return Ok(HashMap::new());
        }

        info!("Fetching quotes for {} instruments", instruments.len());

        // Build query string manually since reqwest form encoding won't repeat keys
        let qs = instruments
            .iter()
            .map(|i| format!("i={}", urlencoding(i)))
            .collect::<Vec<_>>()
            .join("&");

        let path = format!("/market/quote?{}", qs);
        self.get(&path).await
    }
}

fn urlencoding(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            ':' => "%3A".to_string(),
            ' ' => "%20".to_string(),
            c => c.to_string(),
        })
        .collect()
}
