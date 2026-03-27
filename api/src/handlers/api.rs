use crate::AppState;
use axum::{
    Json, debug_handler,
    extract::State,
    http::StatusCode,
};
use shared::{AppError, HealthResponse, OrderRequest, OrderResponse};
use std::sync::Arc;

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
    if let Err(e) = app_state.queue.push_order(&payload).await {
        eprintln!("Failed to push order to queue: {}", e);
        return Err(AppError {
            message: "Failed to process order".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        });
    }
    println!("Order pushed to queue: {:?}", payload);

    let order = OrderResponse {
        order_id: uuid::Uuid::new_v4().to_string(),
        status: "created".to_string(),
        message: "Order created successfully".to_string(),
    };

    Ok(Json(order))
}
