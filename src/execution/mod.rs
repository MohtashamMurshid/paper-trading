use rust_decimal::Decimal;

use crate::types::{Fill, OrderRequest, Side};

#[derive(Debug, Clone)]
pub struct ExecutionConfig {
    pub slippage_bps: Decimal,
    pub fee_bps: Decimal,
}

#[derive(Debug, Clone)]
pub struct ExecutionEngine {
    config: ExecutionConfig,
}

impl ExecutionEngine {
    pub fn new(config: ExecutionConfig) -> Self {
        Self { config }
    }

    pub fn execute(&self, order: &OrderRequest) -> Fill {
        let slippage_multiplier = self.config.slippage_bps / Decimal::from(10_000u32);
        let fill_price = match order.side {
            Side::Buy => order.reference_price * (Decimal::ONE + slippage_multiplier),
            Side::Sell => order.reference_price * (Decimal::ONE - slippage_multiplier),
        };

        let gross_notional = fill_price * order.quantity;
        let fee_paid = gross_notional * (self.config.fee_bps / Decimal::from(10_000u32));

        Fill {
            symbol: order.symbol.clone(),
            side: order.side,
            quantity: order.quantity,
            fill_price,
            gross_notional,
            fee_paid,
            slippage_bps: self.config.slippage_bps,
            ts_ms: order.ts_ms,
        }
    }
}
