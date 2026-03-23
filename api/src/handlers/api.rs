use core::time;

use axum::{Json, debug_handler, extract::rejection::JsonRejection, http::StatusCode, response::{IntoResponse,Response}};
use serde::{Serialize ,Deserialize};
use serde_json::json;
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

pub async fn create_order(Json(payload): Json<OrderRequest>) -> Result<Json<OrderResponse>, AppError> {

    if payload.user_id.trim().is_empty() || payload.product_id.trim().is_empty() || payload.quantity == 0 {
        return Err(AppError {
            message: "Invalid request".to_string(),
            status_code: StatusCode::BAD_REQUEST,
        });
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

#[derive(Debug, Deserialize)]
pub struct OrderRequest {
    pub user_id: String,
    pub product_id: String,
    pub quantity: u32,
    pub payment: PaymentStatus,

}

#[derive(Debug, Deserialize)]
pub enum PaymentStatus{
    INITIATED,
    PENDING,
    COMPLETED,
    FAILED,
}

#[derive(Debug)]
pub struct AppError {
    pub message : String,
    pub status_code : StatusCode,

}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status_code = self.status_code;
        let message = self.message.clone();
        
        (status_code, Json(json!({
            "message": message,
            "status_code": status_code.as_u16()
        }))).into_response()
    }
}

