pub mod routes;

use std::sync::Arc;

use anyhow::Context;
use tokio::sync::{RwLock, broadcast};

use crate::types::DashboardState;

#[derive(Clone)]
pub struct WebState {
    snapshot: Arc<RwLock<DashboardState>>,
    updates_tx: broadcast::Sender<DashboardState>,
}

impl WebState {
    pub fn new(initial_state: DashboardState) -> Self {
        let (updates_tx, _) = broadcast::channel(512);
        Self {
            snapshot: Arc::new(RwLock::new(initial_state)),
            updates_tx,
        }
    }

    pub async fn publish(&self, state: DashboardState) {
        {
            let mut lock = self.snapshot.write().await;
            *lock = state.clone();
        }
        let _ = self.updates_tx.send(state);
    }

    pub async fn current(&self) -> DashboardState {
        self.snapshot.read().await.clone()
    }

    pub fn subscribe(&self) -> broadcast::Receiver<DashboardState> {
        self.updates_tx.subscribe()
    }
}

pub async fn serve(bind_addr: &str, state: WebState) -> anyhow::Result<()> {
    let app = routes::router(state);
    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .with_context(|| format!("Failed binding web server to {}", bind_addr))?;
    axum::serve(listener, app)
        .await
        .context("Web server failed unexpectedly")
}
