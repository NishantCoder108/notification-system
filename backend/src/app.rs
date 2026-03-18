use crate::{handlers, state::AppState};
use axum::{
    Router,
    routing::{get, post},
};
use tower_http::trace::TraceLayer;

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(handlers::health))
        .route("/orders", post(handlers::create_order))
        .route("/orders/{order_id}", get(handlers::get_order))
        .route("/notifications/{order_id}", get(handlers::get_notification))
        .route("/ws/notifications", get(handlers::notifications_ws))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}
