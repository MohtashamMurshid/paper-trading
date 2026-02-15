#[path = "../src/types.rs"]
mod types;
#[path = "../src/risk/mod.rs"]
mod risk;

use std::time::Duration;

use risk::{PortfolioView, RiskConfig, RiskManager};
use rust_decimal::Decimal;
use types::{OrderRequest, Side};

fn order(side: Side, qty: i64, px: i64) -> OrderRequest {
    OrderRequest {
        symbol: "BTCUSDT".to_string(),
        side,
        quantity: Decimal::from(qty),
        reference_price: Decimal::from(px),
        reason: "test".to_string(),
        ts_ms: 1,
    }
}

#[test]
fn blocks_excess_notional() {
    let mgr = RiskManager::new(RiskConfig {
        max_position_qty: Decimal::from(10),
        max_notional: Decimal::from(100),
        min_trade_interval: Duration::from_secs(0),
    });

    let p = PortfolioView {
        position_qty: Decimal::ZERO,
    };
    let o = order(Side::Buy, 2, 60);
    assert!(mgr.can_execute(&p, &o).is_err());
}

#[test]
fn blocks_sell_without_position() {
    let mgr = RiskManager::new(RiskConfig {
        max_position_qty: Decimal::from(10),
        max_notional: Decimal::from(1000),
        min_trade_interval: Duration::from_secs(0),
    });
    let p = PortfolioView {
        position_qty: Decimal::ZERO,
    };
    let o = order(Side::Sell, 1, 100);
    assert!(mgr.can_execute(&p, &o).is_err());
}
