use std::time::Duration;

use anyhow::{Context, Result};
use rust_decimal::Decimal;
use tracing::{info, warn};

use crate::{
    config::AppConfig,
    execution::{ExecutionConfig, ExecutionEngine},
    market_data::binance_ws,
    portfolio::Portfolio,
    risk::{PortfolioView, RiskConfig, RiskManager},
    strategy::{Strategy, ema_crossover::EmaCrossover},
    types::{DashboardState, Fill, OrderRequest, Signal, Side},
    web::{self, WebState},
};

pub async fn run(config: AppConfig) -> Result<()> {
    let symbol = config.symbol.to_uppercase();
    let starting_cash = parse_decimal(&config.starting_cash, "starting_cash")?;
    let order_size = parse_decimal(&config.order_size, "order_size")?;
    let max_position_qty = parse_decimal(&config.max_position_qty, "max_position_qty")?;
    let max_notional = parse_decimal(&config.max_notional, "max_notional")?;
    let slippage_bps = parse_decimal(&config.slippage_bps, "slippage_bps")?;
    let fee_bps = parse_decimal(&config.fee_bps, "fee_bps")?;

    let mut strategy = EmaCrossover::new(config.short_ema_period, config.long_ema_period);
    let mut risk_manager = RiskManager::new(RiskConfig {
        max_position_qty,
        max_notional,
        min_trade_interval: Duration::from_secs(config.cooldown_secs),
    });
    let execution = ExecutionEngine::new(ExecutionConfig {
        slippage_bps,
        fee_bps,
    });
    let mut portfolio = Portfolio::new(starting_cash);

    let web_state = WebState::new(DashboardState {
        symbol: symbol.clone(),
        cash: portfolio.cash,
        equity: portfolio.equity(),
        ..DashboardState::empty(symbol.clone())
    });
    let web_bind = config.web_bind.clone();
    let web_state_clone = web_state.clone();
    tokio::spawn(async move {
        if let Err(err) = web::serve(&web_bind, web_state_clone).await {
            warn!("Web server exited with error: {}", err);
        }
    });
    info!("Web dashboard running at http://{}", config.web_bind);

    let (tick_tx, mut tick_rx) = tokio::sync::broadcast::channel(2048);
    let ws_url = config.ws_base_url.clone();
    let market_symbol = symbol.to_lowercase();
    tokio::spawn(async move {
        if let Err(err) = binance_ws::stream_symbol(ws_url, market_symbol, tick_tx).await {
            warn!("Market stream task ended unexpectedly: {}", err);
        }
    });

    let mut latest_fill: Option<Fill> = None;

    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                info!("Received Ctrl+C, shutting down.");
                break;
            }
            tick_result = tick_rx.recv() => {
                let tick = match tick_result {
                    Ok(tick) => tick,
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(skipped)) => {
                        warn!("Tick consumer lagged; skipped {} ticks", skipped);
                        continue;
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                        warn!("Tick channel closed; shutting down.");
                        break;
                    }
                };

                portfolio.on_price_update(tick.price);
                let latest_signal = strategy.on_tick(&tick);

                if matches!(latest_signal, Signal::Buy | Signal::Sell) {
                    let side = if latest_signal == Signal::Buy { Side::Buy } else { Side::Sell };
                    let order = OrderRequest {
                        symbol: symbol.clone(),
                        side,
                        quantity: order_size,
                        reference_price: tick.price,
                        reason: format!("EMA crossover {:?}", latest_signal),
                        ts_ms: tick.ts_ms,
                    };
                    let portfolio_view = PortfolioView { position_qty: portfolio.position.quantity };
                    if let Err(reason) = risk_manager.can_execute(&portfolio_view, &order) {
                        info!("Risk blocked order: {}", reason);
                    } else {
                        let fill = execution.execute(&order);
                        portfolio.apply_fill(&fill);
                        risk_manager.record_trade();
                        info!(
                            "Executed {:?} {} {} at {}",
                            fill.side, fill.quantity, fill.symbol, fill.fill_price
                        );
                        latest_fill = Some(fill);
                    }
                }

                let dashboard = DashboardState {
                    symbol: symbol.clone(),
                    last_price: tick.price,
                    cash: portfolio.cash,
                    equity: portfolio.equity(),
                    position_qty: portfolio.position.quantity,
                    average_entry: portfolio.position.average_entry,
                    unrealized_pnl: portfolio.unrealized_pnl(),
                    realized_pnl: portfolio.realized_pnl,
                    trade_count: portfolio.trade_count,
                    latest_signal,
                    latest_fill: latest_fill.clone(),
                    updated_at_ms: chrono::Utc::now().timestamp_millis(),
                };
                web_state.publish(dashboard).await;
            }
        }
    }

    Ok(())
}

fn parse_decimal(value: &str, label: &str) -> Result<Decimal> {
    Decimal::from_str_exact(value).with_context(|| format!("Invalid decimal for {}", label))
}
