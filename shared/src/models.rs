use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateOrderRequest {
    pub customer_id: String,
    pub customer_email: String,
    pub item_name: String,
    pub quantity: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CreateOrderResponse {
    pub order: Order,
    pub notification: NotificationRecord,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Order {
    pub order_id: Uuid,
    pub customer_id: String,
    pub customer_email: String,
    pub item_name: String,
    pub quantity: u32,
    pub created_at: DateTime<Utc>,
}

impl Order {
    pub fn from_request(request: CreateOrderRequest) -> Self {
        Self {
            order_id: Uuid::new_v4(),
            customer_id: request.customer_id,
            customer_email: request.customer_email,
            item_name: request.item_name,
            quantity: request.quantity,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationStatus {
    Pending,
    Delivered,
    Failed,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NotificationRecord {
    pub notification_id: Uuid,
    pub order_id: Uuid,
    pub customer_id: String,
    pub customer_email: String,
    pub status: NotificationStatus,
    pub message: String,
    pub created_at: DateTime<Utc>,
    pub processed_at: Option<DateTime<Utc>>,
    pub delivery_channels: Vec<String>,
    pub error: Option<String>,
}

impl NotificationRecord {
    pub fn pending_from_order(order: &Order) -> Self {
        Self {
            notification_id: Uuid::new_v4(),
            order_id: order.order_id,
            customer_id: order.customer_id.clone(),
            customer_email: order.customer_email.clone(),
            status: NotificationStatus::Pending,
            message: format!(
                "Order {} placed for {} x {}",
                order.order_id, order.quantity, order.item_name
            ),
            created_at: Utc::now(),
            processed_at: None,
            delivery_channels: Vec::new(),
            error: None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NotificationEvent {
    pub notification_id: Uuid,
    pub order_id: Uuid,
    pub customer_id: String,
    pub customer_email: String,
    pub status: NotificationStatus,
    pub message: String,
    pub processed_at: DateTime<Utc>,
    pub delivery_channels: Vec<String>,
    pub worker_name: String,
    pub error: Option<String>,
}
