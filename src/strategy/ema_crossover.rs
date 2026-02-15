use rust_decimal::Decimal;

use crate::strategy::Strategy;
use crate::types::{MarketTick, Signal};

#[derive(Debug, Clone)]
pub struct EmaCrossover {
    short_period: usize,
    long_period: usize,
    short_ema: Option<Decimal>,
    long_ema: Option<Decimal>,
    last_relation: Option<i8>,
}

impl EmaCrossover {
    pub fn new(short_period: usize, long_period: usize) -> Self {
        Self {
            short_period,
            long_period,
            short_ema: None,
            long_ema: None,
            last_relation: None,
        }
    }

    fn alpha(period: usize) -> Decimal {
        let numerator = Decimal::from(2u32);
        let denominator = Decimal::from((period + 1) as u32);
        numerator / denominator
    }

    fn next_ema(prev: Option<Decimal>, price: Decimal, period: usize) -> Decimal {
        match prev {
            Some(prev_ema) => {
                let alpha = Self::alpha(period);
                alpha * price + (Decimal::ONE - alpha) * prev_ema
            }
            None => price,
        }
    }
}

impl Strategy for EmaCrossover {
    fn on_tick(&mut self, tick: &MarketTick) -> Signal {
        self.short_ema = Some(Self::next_ema(self.short_ema, tick.price, self.short_period));
        self.long_ema = Some(Self::next_ema(self.long_ema, tick.price, self.long_period));

        let (short, long) = match (self.short_ema, self.long_ema) {
            (Some(s), Some(l)) => (s, l),
            _ => return Signal::Hold,
        };

        let relation = if short > long {
            1
        } else if short < long {
            -1
        } else {
            0
        };

        let signal = match self.last_relation {
            Some(prev) if prev <= 0 && relation > 0 => Signal::Buy,
            Some(prev) if prev >= 0 && relation < 0 => Signal::Sell,
            _ => Signal::Hold,
        };

        self.last_relation = Some(relation);
        signal
    }
}
