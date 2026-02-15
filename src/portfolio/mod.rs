use rust_decimal::Decimal;

use crate::types::{Fill, Position, Side};

#[derive(Debug, Clone)]
pub struct Portfolio {
    pub cash: Decimal,
    pub position: Position,
    pub realized_pnl: Decimal,
    pub last_price: Decimal,
    pub trade_count: usize,
}

impl Portfolio {
    pub fn new(starting_cash: Decimal) -> Self {
        Self {
            cash: starting_cash,
            position: Position::default(),
            realized_pnl: Decimal::ZERO,
            last_price: Decimal::ZERO,
            trade_count: 0,
        }
    }

    pub fn on_price_update(&mut self, price: Decimal) {
        self.last_price = price;
    }

    pub fn apply_fill(&mut self, fill: &Fill) {
        self.trade_count += 1;
        match fill.side {
            Side::Buy => {
                let total_cost = fill.gross_notional + fill.fee_paid;
                self.cash -= total_cost;

                let old_qty = self.position.quantity;
                let new_qty = old_qty + fill.quantity;
                if new_qty > Decimal::ZERO {
                    let old_cost_basis = self.position.average_entry * old_qty;
                    let new_cost_basis = old_cost_basis + fill.gross_notional;
                    self.position.average_entry = new_cost_basis / new_qty;
                    self.position.quantity = new_qty;
                }
            }
            Side::Sell => {
                let proceeds = fill.gross_notional - fill.fee_paid;
                self.cash += proceeds;

                let qty_sold = fill.quantity.min(self.position.quantity);
                let realized = (fill.fill_price - self.position.average_entry) * qty_sold - fill.fee_paid;
                self.realized_pnl += realized;
                self.position.quantity -= qty_sold;

                if self.position.quantity <= Decimal::ZERO {
                    self.position.quantity = Decimal::ZERO;
                    self.position.average_entry = Decimal::ZERO;
                }
            }
        }
    }

    pub fn unrealized_pnl(&self) -> Decimal {
        if self.position.quantity <= Decimal::ZERO {
            return Decimal::ZERO;
        }
        (self.last_price - self.position.average_entry) * self.position.quantity
    }

    pub fn equity(&self) -> Decimal {
        self.cash + self.position.quantity * self.last_price
    }
}
