use std::time::{Duration, Instant};

use rust_decimal::Decimal;

use crate::types::{OrderRequest, Side};

#[derive(Debug, Clone)]
pub struct RiskConfig {
    pub max_position_qty: Decimal,
    pub max_notional: Decimal,
    pub min_trade_interval: Duration,
}

#[derive(Debug, Clone)]
pub struct PortfolioView {
    pub position_qty: Decimal,
}

#[derive(Debug, Clone)]
pub struct RiskManager {
    config: RiskConfig,
    last_trade_at: Option<Instant>,
}

impl RiskManager {
    pub fn new(config: RiskConfig) -> Self {
        Self {
            config,
            last_trade_at: None,
        }
    }

    pub fn can_execute(
        &self,
        portfolio: &PortfolioView,
        order: &OrderRequest,
    ) -> Result<(), String> {
        let notional = order.reference_price * order.quantity;
        if notional > self.config.max_notional {
            return Err(format!(
                "Order notional {} exceeds max_notional {}",
                notional, self.config.max_notional
            ));
        }

        let projected_qty = match order.side {
            Side::Buy => portfolio.position_qty + order.quantity,
            Side::Sell => portfolio.position_qty - order.quantity,
        };

        if projected_qty.abs() > self.config.max_position_qty {
            return Err(format!(
                "Projected position {} exceeds max_position_qty {}",
                projected_qty, self.config.max_position_qty
            ));
        }

        if matches!(order.side, Side::Sell) && portfolio.position_qty <= Decimal::ZERO {
            return Err("Cannot sell without a long position".to_string());
        }

        if let Some(last_trade_at) = self.last_trade_at
            && last_trade_at.elapsed() < self.config.min_trade_interval
        {
            return Err("Trade blocked by cooldown".to_string());
        }

        Ok(())
    }

    pub fn record_trade(&mut self) {
        self.last_trade_at = Some(Instant::now());
    }
}
