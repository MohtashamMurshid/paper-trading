#[path = "../src/types.rs"]
mod types;
#[path = "../src/execution/mod.rs"]
mod execution;

use execution::{ExecutionConfig, ExecutionEngine};
use rust_decimal::Decimal;
use types::{OrderRequest, Side};

#[test]
fn buy_applies_positive_slippage_and_fee() {
    let engine = ExecutionEngine::new(ExecutionConfig {
        slippage_bps: Decimal::from(10),
        fee_bps: Decimal::from(5),
    });
    let order = OrderRequest {
        symbol: "BTCUSDT".to_string(),
        side: Side::Buy,
        quantity: Decimal::ONE,
        reference_price: Decimal::from(100),
        reason: "test".to_string(),
        ts_ms: 1,
    };

    let fill = engine.execute(&order);
    assert!(fill.fill_price > Decimal::from(100));
    assert!(fill.fee_paid > Decimal::ZERO);
}

#[test]
fn sell_applies_negative_slippage() {
    let engine = ExecutionEngine::new(ExecutionConfig {
        slippage_bps: Decimal::from(10),
        fee_bps: Decimal::from(0),
    });
    let order = OrderRequest {
        symbol: "BTCUSDT".to_string(),
        side: Side::Sell,
        quantity: Decimal::ONE,
        reference_price: Decimal::from(100),
        reason: "test".to_string(),
        ts_ms: 1,
    };

    let fill = engine.execute(&order);
    assert!(fill.fill_price < Decimal::from(100));
}
