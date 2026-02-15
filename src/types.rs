use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Signal {
    Buy,
    Sell,
    Hold,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketTick {
    pub symbol: String,
    pub price: Decimal,
    pub quantity: Decimal,
    pub ts_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderRequest {
    pub symbol: String,
    pub side: Side,
    pub quantity: Decimal,
    pub reference_price: Decimal,
    pub reason: String,
    pub ts_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fill {
    pub symbol: String,
    pub side: Side,
    pub quantity: Decimal,
    pub fill_price: Decimal,
    pub gross_notional: Decimal,
    pub fee_paid: Decimal,
    pub slippage_bps: Decimal,
    pub ts_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Position {
    pub quantity: Decimal,
    pub average_entry: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardState {
    pub symbol: String,
    pub last_price: Decimal,
    pub cash: Decimal,
    pub equity: Decimal,
    pub position_qty: Decimal,
    pub average_entry: Decimal,
    pub unrealized_pnl: Decimal,
    pub realized_pnl: Decimal,
    pub trade_count: usize,
    pub latest_signal: Signal,
    pub latest_fill: Option<Fill>,
    pub updated_at_ms: i64,
}

impl DashboardState {
    pub fn empty(symbol: String) -> Self {
        Self {
            symbol,
            last_price: Decimal::ZERO,
            cash: Decimal::ZERO,
            equity: Decimal::ZERO,
            position_qty: Decimal::ZERO,
            average_entry: Decimal::ZERO,
            unrealized_pnl: Decimal::ZERO,
            realized_pnl: Decimal::ZERO,
            trade_count: 0,
            latest_signal: Signal::Hold,
            latest_fill: None,
            updated_at_ms: 0,
        }
    }
}
