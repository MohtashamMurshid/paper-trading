use clap::Parser;

#[derive(Debug, Clone, Parser)]
#[command(name = "paper-trading-engine")]
#[command(about = "Async Rust paper trading engine with real-time dashboard")]
pub struct AppConfig {
    #[arg(long, env = "PT_SYMBOL", default_value = "btcusdt")]
    pub symbol: String,

    #[arg(long, env = "PT_WS_URL", default_value = "wss://stream.binance.com:9443/ws")]
    pub ws_base_url: String,

    #[arg(long, env = "PT_STARTING_CASH", default_value = "10000")]
    pub starting_cash: String,

    #[arg(long, env = "PT_ORDER_SIZE", default_value = "0.001")]
    pub order_size: String,

    #[arg(long, env = "PT_SHORT_EMA", default_value_t = 9)]
    pub short_ema_period: usize,

    #[arg(long, env = "PT_LONG_EMA", default_value_t = 21)]
    pub long_ema_period: usize,

    #[arg(long, env = "PT_MAX_POSITION_QTY", default_value = "0.02")]
    pub max_position_qty: String,

    #[arg(long, env = "PT_MAX_NOTIONAL", default_value = "5000")]
    pub max_notional: String,

    #[arg(long, env = "PT_COOLDOWN_SECS", default_value_t = 10)]
    pub cooldown_secs: u64,

    #[arg(long, env = "PT_SLIPPAGE_BPS", default_value = "2")]
    pub slippage_bps: String,

    #[arg(long, env = "PT_FEE_BPS", default_value = "5")]
    pub fee_bps: String,

    #[arg(long, env = "PT_WEB_BIND", default_value = "127.0.0.1:8080")]
    pub web_bind: String,
}
