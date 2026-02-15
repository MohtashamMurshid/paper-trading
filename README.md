# Rust Paper Trading Engine

Async paper trading engine in Rust that consumes live Binance market data, runs an EMA crossover strategy, applies risk checks, simulates execution, and exposes a real-time web dashboard.

## Features

- Tokio async runtime with concurrent tasks for data, engine loop, and web server
- Binance Spot WebSocket market feed (`aggTrade`)
- Strategy pattern with EMA crossover starter strategy
- Risk controls: max position, max notional, cooldown, and sell-position validation
- Paper execution with configurable slippage + fee model
- Portfolio tracking: cash, position, realized/unrealized PnL, equity
- Real-time web dashboard (`axum` + SSE)

## Architecture

`Market Data Feed -> Strategy Engine -> Risk Manager -> Execution Engine -> Portfolio Tracker -> Web UI`

## Quick Start

```bash
cd web/app
npm install
npm run build
cd ../..
cargo run
```

Then open:

`http://127.0.0.1:8080`

The Axum server serves the React dashboard from `web/app/dist`.

## Frontend Development

Run the React app with hot-reload during UI iteration:

```bash
cd web/app
npm run dev
```

By default this runs on `http://127.0.0.1:5173`. The included Vite config proxies `/api/*` to `http://127.0.0.1:8080`.

## CLI / Environment Config

All options can be provided as CLI flags or environment variables:

- `--symbol` / `PT_SYMBOL` (default: `btcusdt`)
- `--ws-base-url` / `PT_WS_URL`
- `--starting-cash` / `PT_STARTING_CASH`
- `--order-size` / `PT_ORDER_SIZE`
- `--short-ema-period` / `PT_SHORT_EMA`
- `--long-ema-period` / `PT_LONG_EMA`
- `--max-position-qty` / `PT_MAX_POSITION_QTY`
- `--max-notional` / `PT_MAX_NOTIONAL`
- `--cooldown-secs` / `PT_COOLDOWN_SECS`
- `--slippage-bps` / `PT_SLIPPAGE_BPS`
- `--fee-bps` / `PT_FEE_BPS`
- `--web-bind` / `PT_WEB_BIND`

Example:

```bash
cargo run -- --symbol btcusdt --order-size 0.002 --web-bind 127.0.0.1:9090
```

## Tests

```bash
cargo test
```
