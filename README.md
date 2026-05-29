# ⚡ kite-tui

> A beautiful, production-grade terminal UI dashboard for Zerodha Kite Connect.  
> Monitor live positions, portfolio & watchlist — all from your terminal.

```
┌──────────────────────────────────────────────────────────────────────────┐
│  ⚡ kite-tui  yashsaliya   │  ● MARKET OPEN  NSE/BSE  │  29 May 2026  ₹+2,341 ▲  │
├───────────────┬──────────────────────────────────────┬────────────────────┤
│ 👁 Watchlist  │  1 Positions         2 Holdings      │ 📈 Portfolio       │
│               │ ─────────────────────────────────── │                    │
│ ▶ INFY    NSE │ SYMBOL    QTY  AVG    LTP    P&L     │  Day P&L           │
│   1455.00     │ INFY       10  1420  1455  ▲350.00   │ ▲ ₹2,341.00       │
│   ▲ 0.42%     │ TCS         5  3200  3180  ▼-100.00  │                    │
│ ─────────── │ HDFCBANK   20  1600  1645  ▲900.00   │  Total P&L         │
│  RELIANCE NSE │                                      │ ▲ ₹8,920.00       │
│   2450.20     │                                      │                    │
│   ▲ 1.12%     │                                      │  Returns % ████░░ │
│  ─────────── │                                      │ +4.20%             │
│  TCS      NSE │                                      │                    │
│   3182.50     │                                      │  Details           │
│   ▼ -0.55%    │                                      │  Invested ₹1,24k  │
├───────────────┴──────────────────────────────────────┴────────────────────┤
│ [q]quit  [1]positions  [2]holdings  [tab]focus  [↑↓]navigate  [r]refresh │
└──────────────────────────────────────────────────────────────────────────┘
```

## Features

- 📊 **Live Positions** — Real-time P&L, LTP, quantity, and day change
- 💼 **Holdings** — Long-term equity with invested vs current value
- 👁 **Watchlist** — WebSocket-powered live price ticks with ▲▼ indicators and flash animations
- 📈 **Portfolio Summary** — Day P&L card, total P&L, returns gauge, and details
- ⚡ **Real-time** — Kite WebSocket ticker with auto-reconnect
- 🔒 **Secure** — Access tokens stored in OS keychain (macOS Keychain / Linux SecretService)
- 🎨 **Beautiful** — GitHub dark theme, color-coded P&L, animated spinner

## Installation

### Prerequisites

- Rust 1.75+ (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- A Zerodha account with [Kite Connect](https://kite.trade) developer access ($2000/month plan)

### Build

```bash
git clone <repo>
cd kite-tui
cargo build --release
# Binary at: target/release/kite-tui
```

## Configuration

On first run, a default config is created at `~/.config/kite-tui/config.toml`.

Edit it to add your credentials and customize your watchlist:

```toml
[kite]
api_key = "your_api_key"
api_secret = "your_api_secret"

[app]
refresh_interval_secs = 30  # How often to refresh positions/holdings
tick_rate_ms = 250           # UI refresh rate

[watchlist]
instruments = [
  { token = 408065,  symbol = "INFY",      exchange = "NSE" },
  { token = 884737,  symbol = "RELIANCE",  exchange = "NSE" },
  { token = 2953217, symbol = "TCS",       exchange = "NSE" },
]
```

> **Finding Instrument Tokens:**
> ```bash
> curl "https://api.kite.trade/instruments/NSE" | grep -i "INFY"
> ```

## Usage

```bash
# Run (will prompt for auth on first launch)
./target/release/kite-tui

# Use a custom config file
./target/release/kite-tui --config /path/to/config.toml

# Logout (clear stored access token)
./target/release/kite-tui --logout
```

## Authentication

kite-tui uses the Kite Connect OAuth flow:

1. On first run, it prints a login URL
2. Open the URL in your browser and log in with your Zerodha credentials
3. Copy the `request_token` from the redirect URL
4. Paste it back into the terminal

The access token is securely stored in your OS keychain and reused on subsequent launches.

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `q` / `Ctrl+C` | Quit |
| `1` | Switch to Positions tab |
| `2` | Switch to Holdings tab |
| `Tab` | Cycle focus between panels |
| `↑` / `k` | Navigate up |
| `↓` / `j` | Navigate down |
| `r` | Force refresh data |

## Logs

Logs are written to `~/.local/share/kite-tui/kite-tui.log` (doesn't pollute stdout).

```bash
tail -f ~/.local/share/kite-tui/kite-tui.log
```

## Architecture

```
src/
├── main.rs          # Entry point, event loop
├── app/             # Central state machine
├── api/             # Kite HTTP + WebSocket client
├── config/          # TOML settings
├── events/          # AppEvent enum, key mapping
├── models/          # Position, Holding, Tick types
├── tui/             # Terminal init + panic hook
└── ui/              # Ratatui widgets and screens
```

## License

MIT
