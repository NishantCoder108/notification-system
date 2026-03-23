use axum::{
    extract::Path,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing::{info, Level};
use tracing_subscriber;

// #[derive(Serialize, Deserialize)]
// struct Notification {
//     id: String,
//     title: String,
//     message: String,
//     timestamp: chrono::DateTime<chrono::Utc>,
// }

// #[derive(Serialize)]
// struct HealthResponse {
//     status: String,
//     service: String,
// }

// async fn health_check() -> Json<HealthResponse> {
//     Json(HealthResponse {
//         status: "healthy".to_string(),
//         service: "notification-system".to_string(),
//     })
// }

// async fn get_notifications() -> Json<Vec<Notification>> {
//     let notifications = vec![
//         Notification {
//             id: "1".to_string(),
//             title: "Welcome".to_string(),
//             message: "Welcome to the notification system!".to_string(),
//             timestamp: chrono::Utc::now(),
//         },
//     ];
//     Json(notifications)
// }



// async fn create_notification(
//     Json(payload): Json<serde_json::Value>,
// ) -> Result<Json<Notification>, StatusCode> {
//     let notification = Notification {
//         id: uuid::Uuid::new_v4().to_string(),
//         title: payload["title"].as_str().unwrap_or("New Notification").to_string(),
//         message: payload["message"].as_str().unwrap_or("").to_string(),
//         timestamp: chrono::Utc::now(),
//     };
    
//     Ok(Json(notification))
// }

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/notifications", get(get_notifications))
        .route("/notifications", post(create_notification));

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    info!("Notification system server listening on {}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
