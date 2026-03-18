mod app;
mod events;
mod handlers;
mod state;

use anyhow::{Context, Result};
use shared::AppConfig;
use state::AppState;
use std::{collections::HashMap, net::SocketAddr, sync::Arc};
use tokio::sync::{RwLock, broadcast};
use tracing::{error, info};
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();

    let config = AppConfig::from_env();
    let redis_client = redis::Client::open(config.redis_url.clone())
        .context("failed to create Redis client for backend")?;
    let (ws_broadcast, _) = broadcast::channel(512);

    let state = AppState {
        orders: Arc::new(RwLock::new(HashMap::<Uuid, shared::Order>::new())),
        notifications: Arc::new(RwLock::new(HashMap::new())),
        redis_client: redis_client.clone(),
        ws_broadcast,
    };

    tokio::spawn({
        let state = state.clone();
        async move {
            if let Err(error) = events::consume_notification_events(state).await {
                error!(?error, "notification event consumer stopped");
            }
        }
    });

    let app = app::build_router(state);
    let address: SocketAddr = format!("{}:{}", config.backend_host, config.backend_port)
        .parse()
        .context("invalid backend socket address")?;

    info!(%address, "backend listening");
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .context("failed to bind backend listener")?;
    axum::serve(listener, app)
        .await
        .context("backend server stopped unexpectedly")?;
    Ok(())
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "backend=info,shared=info,tower_http=info".to_string()),
        )
        .with_target(false)
        .compact()
        .init();
}
