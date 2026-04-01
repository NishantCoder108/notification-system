use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

pub const EMAIL_QUEUE_NAME: &str = "email_queue";

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct OrderResponse {
    pub order_id: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct CreateOrderRequest {
    pub user_id: String,
    pub product_id: String,
    pub quantity: u32,
    pub payment: PaymentStatus,
    pub email: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct EmailJob {
    pub order_id: String,
    pub email: String,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq)]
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

#[cfg(test)]
mod tests {
    use super::{EmailJob, PaymentStatus};

    #[test]
    fn email_job_roundtrips_through_json() {
        let job = EmailJob {
            order_id: "order-123".to_string(),
            email: "customer@example.com".to_string(),
            subject: "Order created".to_string(),
            body: format!("Payment status: {:?}", PaymentStatus::COMPLETED),
        };

        let json = serde_json::to_string(&job).expect("email job should serialize");
        let parsed: EmailJob = serde_json::from_str(&json).expect("email job should deserialize");

        assert_eq!(parsed, job);
    }
}
