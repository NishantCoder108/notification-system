use std::sync::Arc;
use redis::AsyncCommands;
use axum::{
    Json, debug_handler, extract::State, http::StatusCode, response::{IntoResponse, Response}
};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::AppState;
// use time_library::Timestamp;

pub async fn health_check() -> Result<Json<HealthResponse>, AppError> {
    //check db connection
    //if db connection is not available, return error
    //if db connection is available, return success

    let something_else = true;
    if something_else {
        return Err(AppError {
            message: "Database connection failed".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        });
    }

    Ok(Json(HealthResponse {
        status: "healthy".to_string(),
        service: "notification-system".to_string(),
    }))
}

#[debug_handler]
pub async fn create_order(
    State(app_state): State<Arc<AppState>>,
    Json(payload): Json<OrderRequest>,
) -> Result<Json<OrderResponse>, AppError> {
    if payload.user_id.trim().is_empty()
        || payload.product_id.trim().is_empty()
        || payload.quantity == 0
    {
        return Err(AppError {
            message: "Invalid request".to_string(),
            status_code: StatusCode::BAD_REQUEST,
        });
    }

    //store at in-memory database
    {
        let mut db = app_state.db.lock().unwrap();
        db.insert(payload.user_id.clone(), payload.clone());
    }

    //send notification to message queue
    // if let Err(e) = app_state.queue.push_order(&payload).await {
    //     eprintln!("Failed to push order to queue: {}", e);
    //     return Err(AppError {
    //         message: "Failed to process order".to_string(),
    //         status_code: StatusCode::INTERNAL_SERVER_ERROR,
    //     });
    // }
    // println!("Order pushed to queue: {:?}", payload);

    //  let client = redis::Client::open("redis://127.0.0.1:6379").unwrap();
    // let mut con = client.get_multiplexed_async_connection().await?;
    // redis::cmd("SET")
    //     .arg(&["key2", "bar"])
    //     .exec_async(&mut con)
    //     .await.unwrap_err();
    
    if let Err(e) = app_state.queue.set_item("bar").await{
         eprintln!("Failed to set items: {}", e);
        return  Err(AppError { message: "Failed to set items".to_string(), status_code: StatusCode::BAD_REQUEST });
    }

    let order = OrderResponse {
        order_id: uuid::Uuid::new_v4().to_string(),
        status: "created".to_string(),
        message: "Order created successfully".to_string(),
    };

    Ok(Json(order))
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
}

#[derive(Serialize)]
pub struct OrderResponse {
    pub order_id: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct OrderRequest {
    pub user_id: String,
    pub product_id: String,
    pub quantity: u32,
    pub payment: PaymentStatus,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub enum PaymentStatus {
    INITIATED,
    PENDING,
    COMPLETED,
    FAILED,
}

#[derive(Debug)]
pub struct AppError {
    pub message: String,
    pub status_code: StatusCode,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status_code = self.status_code;
        let message = self.message.clone();

        (
            status_code,
            Json(json!({
                "message": message,
                "status_code": status_code.as_u16()
            })),
        )
            .into_response()
    }
}
