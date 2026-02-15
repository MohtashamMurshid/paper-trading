#[path = "../src/types.rs"]
mod types;
#[path = "../src/strategy/mod.rs"]
mod strategy;

use rust_decimal::Decimal;
use strategy::{Strategy, ema_crossover::EmaCrossover};
use types::{MarketTick, Signal};

fn tick(price: i64, ts_ms: i64) -> MarketTick {
    MarketTick {
        symbol: "BTCUSDT".to_string(),
        price: Decimal::from(price),
        quantity: Decimal::ONE,
        ts_ms,
    }
}

#[test]
fn emits_buy_on_upward_cross() {
    let mut strat = EmaCrossover::new(2, 4);
    let prices = [10, 9, 8, 9, 10, 11, 12];
    let mut got_buy = false;

    for (idx, p) in prices.iter().enumerate() {
        let signal = strat.on_tick(&tick(*p, idx as i64));
        if signal == Signal::Buy {
            got_buy = true;
            break;
        }
    }

    assert!(got_buy, "Expected a buy signal during upward cross");
}
