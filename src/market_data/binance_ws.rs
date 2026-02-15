use std::time::Duration;

use anyhow::Context;
use futures_util::StreamExt;
use rust_decimal::Decimal;
use serde::Deserialize;
use tokio::sync::broadcast;
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{error, info, warn};

use crate::types::MarketTick;

#[derive(Debug, Deserialize)]
struct AggTradeMsg {
    #[serde(rename = "s")]
    symbol: String,
    #[serde(rename = "p")]
    price: String,
    #[serde(rename = "q")]
    quantity: String,
    #[serde(rename = "T")]
    ts_ms: i64,
}

pub async fn stream_symbol(
    ws_base_url: String,
    symbol: String,
    tx: broadcast::Sender<MarketTick>,
) -> anyhow::Result<()> {
    let stream_name = format!("{}@aggTrade", symbol.to_lowercase());
    let endpoint = format!("{}/{}", ws_base_url.trim_end_matches('/'), stream_name);
    let mut backoff = 1u64;

    loop {
        info!("Connecting market data websocket: {}", endpoint);
        match connect_async(&endpoint).await {
            Ok((ws_stream, _)) => {
                info!("Market data stream connected for {}", symbol);
                backoff = 1;
                let (_, mut read) = ws_stream.split();

                while let Some(message) = read.next().await {
                    match message {
                        Ok(Message::Text(raw)) => {
                            let parsed: AggTradeMsg = serde_json::from_str(&raw)
                                .context("Failed to parse Binance aggTrade payload")?;
                            let price = Decimal::from_str_exact(&parsed.price)
                                .context("Invalid price decimal from stream")?;
                            let quantity = Decimal::from_str_exact(&parsed.quantity)
                                .context("Invalid quantity decimal from stream")?;
                            let tick = MarketTick {
                                symbol: parsed.symbol,
                                price,
                                quantity,
                                ts_ms: parsed.ts_ms,
                            };
                            let _ = tx.send(tick);
                        }
                        Ok(Message::Ping(_))
                        | Ok(Message::Pong(_))
                        | Ok(Message::Binary(_))
                        | Ok(Message::Frame(_)) => {}
                        Ok(Message::Close(frame)) => {
                            warn!("Market stream closed: {:?}", frame);
                            break;
                        }
                        Err(err) => {
                            warn!("WebSocket stream error: {}", err);
                            break;
                        }
                    }
                }
            }
            Err(err) => {
                error!("Failed websocket connect: {}", err);
            }
        }

        warn!("Reconnecting market data in {}s", backoff);
        tokio::time::sleep(Duration::from_secs(backoff)).await;
        backoff = (backoff * 2).min(30);
    }
}
