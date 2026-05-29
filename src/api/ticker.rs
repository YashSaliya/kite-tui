use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{error, info, warn};

use crate::models::quote::Tick;

const KITE_TICKER_URL: &str = "wss://ws.kite.trade";

/// Run the Kite WebSocket ticker in a background task.
/// Sends parsed ticks over the provided channel.
pub async fn run_ticker(
    api_key: String,
    access_token: String,
    instrument_tokens: Vec<u32>,
    tx: mpsc::Sender<Vec<Tick>>,
) {
    loop {
        info!("Connecting to Kite Ticker WebSocket...");

        match connect_ticker(&api_key, &access_token, &instrument_tokens, &tx).await {
            Ok(()) => {
                info!("Kite Ticker disconnected normally");
            }
            Err(e) => {
                error!("Kite Ticker error: {:#}", e);
            }
        }

        // Reconnect after a brief pause
        warn!("Reconnecting to Kite Ticker in 5 seconds...");
        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;

        // Stop if the receiver is gone (app is shutting down)
        if tx.is_closed() {
            info!("Ticker channel closed; stopping ticker task");
            return;
        }
    }
}

async fn connect_ticker(
    api_key: &str,
    access_token: &str,
    instrument_tokens: &[u32],
    tx: &mpsc::Sender<Vec<Tick>>,
) -> Result<()> {
    let url = format!(
        "{}?api_key={}&access_token={}",
        KITE_TICKER_URL, api_key, access_token
    );

    let (ws_stream, _) = connect_async(&url)
        .await
        .context("WebSocket connect failed")?;

    info!("Connected to Kite Ticker");

    let (mut write, mut read) = ws_stream.split();

    // Subscribe to instruments
    if !instrument_tokens.is_empty() {
        let subscribe_msg = json!({
            "a": "subscribe",
            "v": instrument_tokens
        });
        write
            .send(Message::Text(subscribe_msg.to_string()))
            .await
            .context("Failed to send subscribe message")?;

        // Set mode to "quote" to get OHLC + volume data
        let mode_msg = json!({
            "a": "mode",
            "v": ["quote", instrument_tokens]
        });
        write
            .send(Message::Text(mode_msg.to_string()))
            .await
            .context("Failed to send mode message")?;

        info!("Subscribed to {} instruments in quote mode", instrument_tokens.len());
    }

    // Read messages
    while let Some(msg) = read.next().await {
        let msg = msg.context("WebSocket read error")?;

        match msg {
            Message::Binary(data) => {
                // Parse binary tick data
                let ticks = if data.len() >= 2 {
                    // Determine packet size heuristically
                    let num_packets = u16::from_be_bytes([data[0], data[1]]) as usize;
                    let remaining = data.len() - 2;

                    if num_packets > 0 && remaining > 0 {
                        let bytes_per_packet = remaining / num_packets;
                        match bytes_per_packet {
                            8 => Tick::from_bytes_ltp(&data),
                            44 => Tick::from_bytes_quote(&data),
                            _ => {
                                // Fall back to quote mode parsing
                                Tick::from_bytes_quote(&data)
                            }
                        }
                    } else {
                        vec![]
                    }
                } else {
                    vec![]
                };

                if !ticks.is_empty() {
                    if tx.send(ticks).await.is_err() {
                        info!("Ticker receiver dropped; stopping");
                        return Ok(());
                    }
                }
            }
            Message::Text(text) => {
                // Kite may send text messages for heartbeat or errors
                if text.contains("\"type\":\"error\"") {
                    error!("Kite Ticker error message: {}", text);
                }
            }
            Message::Ping(data) => {
                write.send(Message::Pong(data)).await.ok();
            }
            Message::Close(_) => {
                info!("Kite Ticker sent close frame");
                break;
            }
            _ => {}
        }
    }

    Ok(())
}
