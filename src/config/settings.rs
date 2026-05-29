use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::models::quote::WatchlistInstrument;

/// Top-level application settings, read from TOML config file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub kite: KiteSettings,
    pub app: AppSettings,
    pub watchlist: WatchlistSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KiteSettings {
    /// Kite Connect API key (from https://developers.kite.trade)
    pub api_key: String,
    /// Kite Connect API secret
    pub api_secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// How often to poll positions & holdings (seconds)
    pub refresh_interval_secs: u64,
    /// How fast the UI ticks (milliseconds)
    pub tick_rate_ms: u64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            refresh_interval_secs: 30,
            tick_rate_ms: 250,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WatchlistSettings {
    pub instruments: Vec<WatchlistInstrument>,
}

impl Settings {
    /// Load settings from the given path (TOML)
    pub fn load(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;
        let settings: Settings =
            toml::from_str(&content).with_context(|| "Failed to parse config file as TOML")?;
        Ok(settings)
    }

    /// Return the default config file path: ~/.config/kite-tui/config.toml
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("kite-tui")
            .join("config.toml")
    }

    /// Write a starter config to disk if it doesn't already exist
    pub fn write_default_if_missing(path: &PathBuf) -> Result<()> {
        if path.exists() {
            return Ok(());
        }

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let default_content = include_str!("../../config/default.toml");
        std::fs::write(path, default_content)
            .with_context(|| format!("Failed to write default config to {}", path.display()))?;

        Ok(())
    }

    /// Validate that essential fields are filled
    pub fn validate(&self) -> Result<()> {
        if self.kite.api_key.is_empty() {
            anyhow::bail!(
                "api_key is not set in config. Please edit your config file and add your Kite API key."
            );
        }
        if self.kite.api_secret.is_empty() {
            anyhow::bail!(
                "api_secret is not set in config. Please edit your config file and add your Kite API secret."
            );
        }
        Ok(())
    }
}
