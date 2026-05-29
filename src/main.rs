use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, Result};
use clap::Parser;
use tokio::sync::mpsc;
use tracing::{error, info};
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

mod api;
mod app;
mod config;
mod events;
mod models;
mod tui;
mod ui;

use api::auth;
use app::App;
use config::Settings;
use events::{AppEvent, handler::spawn_event_reader};
use tui::{Tui, install_panic_hook};

/// kite-tui — A beautiful terminal dashboard for Zerodha Kite Connect
#[derive(Parser, Debug)]
#[command(
    name = "kite-tui",
    version,
    about = "Beautiful terminal dashboard for Zerodha Kite Connect",
    long_about = "Monitor live positions, portfolio & watchlist from your terminal.\nPowered by Kite Connect API and Ratatui."
)]
struct Cli {
    /// Path to config file (default: ~/.config/kite-tui/config.toml)
    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,

    /// Log verbosity (trace, debug, info, warn, error)
    #[arg(short, long, default_value = "info")]
    log_level: String,

    /// Logout and clear stored access token
    #[arg(long)]
    logout: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // ── 1. Init logging (to file — stdout is used by TUI) ──
    let log_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("kite-tui");
    std::fs::create_dir_all(&log_dir).ok();

    let file_appender = RollingFileAppender::new(Rotation::DAILY, &log_dir, "kite-tui.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(cli.log_level.as_str()));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_writer(non_blocking).with_ansi(false))
        .init();

    info!("kite-tui starting up");

    // ── 2. Load config ──
    let config_path = cli
        .config
        .unwrap_or_else(Settings::default_path);

    Settings::write_default_if_missing(&config_path)
        .context("Failed to write default config")?;

    let settings = Settings::load(&config_path)
        .with_context(|| format!("Failed to load config from {}", config_path.display()))?;

    settings.validate().with_context(|| {
        format!(
            "Config validation failed. Please edit: {}",
            config_path.display()
        )
    })?;

    // ── 3. Handle --logout ──
    if cli.logout {
        auth::clear_access_token()?;
        println!("✅ Logged out — access token cleared from keychain.");
        return Ok(());
    }

    // ── 4. Install panic hook (restore terminal on crash) ──
    install_panic_hook();

    // ── 5. Authenticate ──
    let mut kite_client = api::KiteClient::new(settings.kite.api_key.clone())
        .context("Failed to create Kite HTTP client")?;

    let access_token = if let Some(token) = auth::load_access_token() {
        info!("Loaded access token from keychain");
        token
    } else {
        // Run interactive auth flow (prints to terminal before TUI starts)
        auth::run_auth_flow(&mut kite_client, &settings.kite.api_secret).await?
    };

    kite_client.set_access_token(access_token.clone());

    // ── 6. Create event channel ──
    let (event_tx, mut event_rx) = mpsc::channel::<AppEvent>(256);

    // ── 7. Build app state ──
    let mut app = App::new(&settings);

    // ── 8. Spawn background tasks ──

    // 8a. Terminal input events
    spawn_event_reader(event_tx.clone());

    // 8b. Portfolio poller (positions + holdings every N seconds)
    {
        let client = kite_client.clone();
        let tx = event_tx.clone();
        let interval = settings.app.refresh_interval_secs;
        tokio::spawn(async move {
            loop {
                // Positions
                match client.get_positions().await {
                    Ok(pos_resp) => {
                        let _ = tx.send(AppEvent::PositionsUpdated(pos_resp.net)).await;
                    }
                    Err(e) => {
                        error!("Failed to fetch positions: {:#}", e);
                        let _ = tx
                            .send(AppEvent::Error(format!("Positions fetch failed: {}", e)))
                            .await;
                    }
                }

                // Holdings
                match client.get_holdings().await {
                    Ok(holdings) => {
                        let _ = tx.send(AppEvent::HoldingsUpdated(holdings)).await;
                    }
                    Err(e) => {
                        error!("Failed to fetch holdings: {:#}", e);
                        let _ = tx
                            .send(AppEvent::Error(format!("Holdings fetch failed: {}", e)))
                            .await;
                    }
                }

                tokio::time::sleep(Duration::from_secs(interval)).await;
            }
        });
    }

    // 8c. Kite WebSocket ticker (if there are watchlist instruments)
    if !settings.watchlist.instruments.is_empty() {
        let tokens: Vec<u32> = settings
            .watchlist
            .instruments
            .iter()
            .map(|i| i.token)
            .collect();

        let (ticker_tx, mut ticker_rx) = mpsc::channel::<Vec<models::quote::Tick>>(128);
        let api_key = settings.kite.api_key.clone();
        let access_token_clone = access_token.clone();

        // Spawn WebSocket ticker task
        tokio::spawn(api::ticker::run_ticker(
            api_key,
            access_token_clone,
            tokens,
            ticker_tx,
        ));

        // Forward ticker events to app event channel
        let event_tx_clone = event_tx.clone();
        tokio::spawn(async move {
            while let Some(ticks) = ticker_rx.recv().await {
                if event_tx_clone.send(AppEvent::TickerUpdate(ticks)).await.is_err() {
                    break;
                }
            }
        });
    }

    // 8d. UI tick timer
    {
        let tx = event_tx.clone();
        let tick_ms = settings.app.tick_rate_ms;
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(tick_ms)).await;
                if tx.send(AppEvent::Tick).await.is_err() {
                    break;
                }
            }
        });
    }

    // ── 9. Initialize TUI ──
    let mut tui = Tui::new().context("Failed to initialize terminal")?;

    // ── 10. Main event loop ──
    info!("Entering main event loop");
    loop {
        // Draw the current frame
        tui.terminal
            .draw(|frame| ui::render(frame, &app))
            .context("Failed to draw frame")?;

        // Process one event at a time
        if let Some(event) = event_rx.recv().await {
            if app.update(event) {
                break;
            }
        } else {
            // Channel closed — all senders dropped
            break;
        }
    }

    // ── 11. Cleanup ──
    drop(tui); // Restores terminal via Drop impl
    info!("kite-tui exited cleanly");
    println!("👋  Goodbye from kite-tui!");

    Ok(())
}
