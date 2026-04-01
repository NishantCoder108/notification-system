use crate::AppState;
use axum::{Json, debug_handler, extract::State, http::StatusCode};
use lettre::Address;
use shared::{AppError, CreateOrderRequest, EmailJob, HealthResponse, OrderResponse};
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
    Json(payload): Json<CreateOrderRequest>,
) -> Result<Json<OrderResponse>, AppError> {
    validate_create_order_request(&payload)?;
    let payload = normalize_create_order_request(payload);
    let order_id = uuid::Uuid::new_v4().to_string();

    //store at in-memory database
    {
        let mut db = app_state.db.lock().unwrap();
        db.insert(order_id.clone(), payload.clone());
    }

    let email_job = build_email_job(&order_id, &payload);

    //send notification to message queue
    if let Err(e) = app_state.queue.push_email_job(&email_job).await {
        eprintln!("Failed to push email job to queue: {}", e);
        return Err(AppError {
            message: "Failed to process order".to_string(),
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
        });
    }
    println!("Email job pushed to queue: {:?}", email_job);

    let order = OrderResponse {
        order_id,
        status: "created".to_string(),
        message: "Order created successfully".to_string(),
    };

    Ok(Json(order))
}

fn validate_create_order_request(payload: &CreateOrderRequest) -> Result<(), AppError> {
    if payload.user_id.trim().is_empty()
        || payload.product_id.trim().is_empty()
        || payload.quantity == 0
        || payload.email.trim().is_empty()
    {
        return Err(AppError {
            message: "Invalid request".to_string(),
            status_code: StatusCode::BAD_REQUEST,
        });
    }

    payload
        .email
        .trim()
        .parse::<Address>()
        .map_err(|_| AppError {
            message: "Invalid email address".to_string(),
            status_code: StatusCode::BAD_REQUEST,
        })?;

    Ok(())
}

fn normalize_create_order_request(mut payload: CreateOrderRequest) -> CreateOrderRequest {
    payload.user_id = payload.user_id.trim().to_string();
    payload.product_id = payload.product_id.trim().to_string();
    payload.email = payload.email.trim().to_string();
    payload
}

fn build_email_job(order_id: &str, payload: &CreateOrderRequest) -> EmailJob {
    EmailJob {
        order_id: order_id.to_string(),
        email: payload.email.clone(),
        subject: format!("Order created: {}", order_id),
        body: format!(
            "Hello {},\n\nYour order has been created successfully.\n\nOrder ID: {}\nProduct ID: {}\nQuantity: {}\nPayment Status: {:?}\n",
            payload.user_id, order_id, payload.product_id, payload.quantity, payload.payment
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::{build_email_job, validate_create_order_request};
    use axum::http::StatusCode;
    use shared::{CreateOrderRequest, PaymentStatus};

    fn valid_request() -> CreateOrderRequest {
        CreateOrderRequest {
            user_id: "user123".to_string(),
            product_id: "product456".to_string(),
            quantity: 2,
            payment: PaymentStatus::COMPLETED,
            email: "customer@example.com".to_string(),
        }
    }

    #[test]
    fn validate_accepts_valid_request() {
        assert!(validate_create_order_request(&valid_request()).is_ok());
    }

    #[test]
    fn validate_rejects_invalid_email() {
        let mut request = valid_request();
        request.email = "not-an-email".to_string();

        let error = validate_create_order_request(&request).expect_err("email should fail");

        assert_eq!(error.status_code, StatusCode::BAD_REQUEST);
        assert_eq!(error.message, "Invalid email address");
    }

    #[test]
    fn validate_rejects_blank_email() {
        let mut request = valid_request();
        request.email = "   ".to_string();

        let error = validate_create_order_request(&request).expect_err("email should fail");

        assert_eq!(error.status_code, StatusCode::BAD_REQUEST);
        assert_eq!(error.message, "Invalid request");
    }

    #[test]
    fn build_email_job_includes_order_details() {
        let request = valid_request();
        let job = build_email_job("order-123", &request);

        assert_eq!(job.order_id, "order-123");
        assert_eq!(job.email, "customer@example.com");
        assert_eq!(job.subject, "Order created: order-123");
        assert!(job.body.contains("Product ID: product456"));
        assert!(job.body.contains("Quantity: 2"));
    }
}
