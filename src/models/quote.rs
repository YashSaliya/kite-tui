use serde::{Deserialize, Serialize};

/// A live price tick received from the Kite WebSocket ticker
#[derive(Debug, Clone, Default)]
pub struct Tick {
    pub instrument_token: u32,
    pub last_price: f64,
    pub last_traded_quantity: u32,
    pub average_traded_price: f64,
    pub volume_traded: u32,
    pub total_buy_quantity: u32,
    pub total_sell_quantity: u32,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub change: f64,
}

impl Tick {
    /// Change from previous close as percentage
    pub fn change_percent(&self) -> f64 {
        if self.close == 0.0 {
            return 0.0;
        }
        ((self.last_price - self.close) / self.close) * 100.0
    }

    /// Parse binary tick data from Kite Ticker WebSocket (quote mode = 44 bytes/packet)
    pub fn from_bytes_quote(data: &[u8]) -> Vec<Tick> {
        if data.len() < 2 {
            return vec![];
        }

        let num_packets = u16::from_be_bytes([data[0], data[1]]) as usize;
        let mut ticks = Vec::with_capacity(num_packets);
        let mut offset = 2;

        for _ in 0..num_packets {
            // Each quote-mode packet = 4 (token) + 10 * 4 (fields) = 44 bytes
            if offset + 44 > data.len() {
                break;
            }

            let packet = &data[offset..offset + 44];

            // The instrument_token top byte encodes the segment; mask it for display
            let raw_token = u32::from_be_bytes([packet[0], packet[1], packet[2], packet[3]]);
            // Determine divisor: CDS = 10_000_000, all others = 100
            let segment = raw_token >> 24;
            let divisor: f64 = if segment == 3 || segment == 6 { 10_000_000.0 } else { 100.0 };

            let read_price = |i: usize| {
                i32::from_be_bytes([packet[i], packet[i + 1], packet[i + 2], packet[i + 3]]) as f64
                    / divisor
            };
            let read_u32 = |i: usize| {
                u32::from_be_bytes([packet[i], packet[i + 1], packet[i + 2], packet[i + 3]])
            };

            let last_price = read_price(4);
            let close = read_price(40);

            ticks.push(Tick {
                instrument_token: raw_token,
                last_price,
                last_traded_quantity: read_u32(8),
                average_traded_price: read_price(12),
                volume_traded: read_u32(16),
                total_buy_quantity: read_u32(20),
                total_sell_quantity: read_u32(24),
                open: read_price(28),
                high: read_price(32),
                low: read_price(36),
                close,
                change: last_price - close,
            });

            offset += 44;
        }

        ticks
    }

    /// Parse LTP-only binary packets (8 bytes per packet)
    pub fn from_bytes_ltp(data: &[u8]) -> Vec<Tick> {
        if data.len() < 2 {
            return vec![];
        }

        let num_packets = u16::from_be_bytes([data[0], data[1]]) as usize;
        let mut ticks = Vec::with_capacity(num_packets);
        let mut offset = 2;

        for _ in 0..num_packets {
            if offset + 8 > data.len() {
                break;
            }
            let raw_token =
                u32::from_be_bytes([data[offset], data[offset + 1], data[offset + 2], data[offset + 3]]);
            let segment = raw_token >> 24;
            let divisor: f64 = if segment == 3 || segment == 6 { 10_000_000.0 } else { 100.0 };
            let raw_ltp =
                i32::from_be_bytes([data[offset + 4], data[offset + 5], data[offset + 6], data[offset + 7]]);
            ticks.push(Tick {
                instrument_token: raw_token,
                last_price: raw_ltp as f64 / divisor,
                ..Default::default()
            });
            offset += 8;
        }

        ticks
    }
}

/// A REST API quote response
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Quote {
    pub instrument_token: u64,
    pub timestamp: Option<String>,
    pub last_price: f64,
    pub last_quantity: u64,
    pub buy_quantity: u64,
    pub sell_quantity: u64,
    pub volume: u64,
    pub average_price: f64,
    pub net_change: f64,
    pub lower_circuit_limit: f64,
    pub upper_circuit_limit: f64,
    pub ohlc: Ohlc,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Ohlc {
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

/// A watchlist instrument (configured by user)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchlistInstrument {
    pub token: u32,
    pub symbol: String,
    pub exchange: String,
}

/// A watchlist item with live data
#[derive(Debug, Clone)]
pub struct WatchlistItem {
    pub token: u32,
    pub symbol: String,
    pub exchange: String,
    pub last_price: f64,
    pub change: f64,
    pub change_percent: f64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u32,
    /// Flash animation state (true = newly updated)
    pub is_flashing: bool,
    pub tick_direction: TickDirection,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub enum TickDirection {
    Up,
    Down,
    #[default]
    Neutral,
}

impl WatchlistItem {
    pub fn new(token: u32, symbol: String, exchange: String) -> Self {
        Self {
            token,
            symbol,
            exchange,
            last_price: 0.0,
            change: 0.0,
            change_percent: 0.0,
            open: 0.0,
            high: 0.0,
            low: 0.0,
            close: 0.0,
            volume: 0,
            is_flashing: false,
            tick_direction: TickDirection::Neutral,
        }
    }

    /// Update with a live tick
    pub fn update_from_tick(&mut self, tick: &Tick) {
        let old_price = self.last_price;
        self.last_price = tick.last_price;
        self.change = tick.change;
        self.change_percent = tick.change_percent();
        self.open = tick.open;
        self.high = tick.high;
        self.low = tick.low;
        self.close = tick.close;
        self.volume = tick.volume_traded;
        self.is_flashing = true;
        self.tick_direction = if tick.last_price > old_price {
            TickDirection::Up
        } else if tick.last_price < old_price {
            TickDirection::Down
        } else {
            TickDirection::Neutral
        };
    }
}
