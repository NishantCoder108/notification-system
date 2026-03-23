use axum::{
    routing::{get, post},
    Router,
};
use std::{collections::HashMap, net::SocketAddr, sync::{Arc, Mutex}};
use tokio::net::TcpListener;
use tracing::{info, Level};
use tracing_subscriber;

pub mod handlers;
pub use handlers::*;

pub struct AppState {
    
    db: Mutex<HashMap<String, OrderRequest>>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    let app_state = Arc::new(AppState {
        db: Mutex::new(HashMap::new()),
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
