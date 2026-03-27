use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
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

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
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
            Json(serde_json::json!({
                "message": message,
                "status_code": status_code.as_u16()
            })),
        )
            .into_response()
    }
}
