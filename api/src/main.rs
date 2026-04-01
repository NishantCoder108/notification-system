use axum::{
    Router,
    routing::{get, post},
};
use shared::EMAIL_QUEUE_NAME;
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
};
use tokio::net::TcpListener;
use tracing::{Level, info};
use tracing_subscriber;

use api::handlers::api::*;
use api::{AppState, RedisQueue};

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let queue = RedisQueue::new(&redis_url, EMAIL_QUEUE_NAME)
        .await
        .expect("Failed to connect to Redis");

    let app_state = Arc::new(AppState {
        db: Mutex::new(HashMap::new()),
        queue,
    });

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/orders", post(create_order))
        .with_state(app_state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    info!("Notification system server listening on {}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
