pub mod ema_crossover;

use crate::types::{MarketTick, Signal};

pub trait Strategy: Send {
    fn on_tick(&mut self, tick: &MarketTick) -> Signal;
}
