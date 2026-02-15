mod app;
mod config;
mod execution;
mod market_data;
mod portfolio;
mod risk;
mod strategy;
mod types;
mod web;

use anyhow::Result;
use clap::Parser;
use config::AppConfig;

#[tokio::main]
async fn main() -> Result<()> {
    let _ = rustls::crypto::ring::default_provider().install_default();

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .compact()
        .init();

    let config = AppConfig::parse();
    app::run(config).await
}
