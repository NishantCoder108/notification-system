use chrono::{DateTime, Utc};
use redis::{FromRedisValue, RedisError, RedisResult, Value};
use serde::{Deserialize, Serialize};
use std::env;
use thiserror::Error;
use uuid::Uuid;

pub const ORDER_STREAM_KEY: &str = "orders:created";
pub const NOTIFICATION_STREAM_KEY: &str = "notifications:processed";
pub const ORDER_CONSUMER_GROUP: &str = "notification-workers";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub redis_url: String,
    pub backend_host: String,
    pub backend_port: u16,
    pub worker_name: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            redis_url: env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string()),
            backend_host: env::var("BACKEND_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            backend_port: env::var("BACKEND_PORT")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(8080),
            worker_name: env::var("WORKER_NAME")
                .unwrap_or_else(|_| format!("worker-{}", Uuid::new_v4())),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderRequest {
    pub customer_id: String,
    pub customer_email: String,
    pub item_name: String,
    pub quantity: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderResponse {
    pub order: Order,
    pub notification: NotificationRecord,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum NotificationStatus {
    Pending,
    Delivered,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisStreamEnvelope<T> {
    pub event_id: String,
    pub payload: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamPayload<T> {
    pub event_type: String,
    pub payload: T,
}

#[derive(Debug, Error)]
pub enum StreamDecodeError {
    #[error("missing field `{0}` in Redis stream entry")]
    MissingField(&'static str),
    #[error("invalid utf8 field in Redis stream entry")]
    InvalidUtf8,
    #[error("invalid payload json: {0}")]
    InvalidJson(#[from] serde_json::Error),
}

pub fn encode_stream_payload<T>(event_type: &str, payload: &T) -> Result<String, serde_json::Error>
where
    T: Serialize,
{
    serde_json::to_string(&StreamPayload {
        event_type: event_type.to_string(),
        payload,
    })
}

pub fn decode_stream_payload<T>(
    entry: &StreamEntry,
) -> Result<RedisStreamEnvelope<T>, StreamDecodeError>
where
    T: for<'de> Deserialize<'de>,
{
    let raw_payload = entry
        .fields
        .iter()
        .find(|field| field.name == "payload")
        .map(|field| field.value.as_str())
        .ok_or(StreamDecodeError::MissingField("payload"))?;

    Ok(RedisStreamEnvelope {
        event_id: entry.id.clone(),
        payload: serde_json::from_str(raw_payload)?,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamEntry {
    pub id: String,
    pub fields: Vec<StreamField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamField {
    pub name: String,
    pub value: String,
}

impl FromRedisValue for StreamEntry {
    fn from_redis_value(value: &Value) -> RedisResult<Self> {
        let values: Vec<Value> = FromRedisValue::from_redis_value(value)?;
        if values.len() != 2 {
            return Err(RedisError::from((
                redis::ErrorKind::TypeError,
                "invalid stream entry",
            )));
        }

        let id: String = FromRedisValue::from_redis_value(&values[0])?;
        let raw_fields: Vec<Value> = FromRedisValue::from_redis_value(&values[1])?;

        if raw_fields.len() % 2 != 0 {
            return Err(RedisError::from((
                redis::ErrorKind::TypeError,
                "invalid stream fields",
            )));
        }

        let mut fields = Vec::with_capacity(raw_fields.len() / 2);
        let mut iter = raw_fields.into_iter();
        while let (Some(name), Some(value)) = (iter.next(), iter.next()) {
            fields.push(StreamField {
                name: String::from_redis_value(&name)?,
                value: String::from_redis_value(&value)?,
            });
        }

        Ok(StreamEntry { id, fields })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes_stream_payload() {
        let order = Order {
            order_id: Uuid::nil(),
            customer_id: "customer-1".to_string(),
            customer_email: "customer@example.com".to_string(),
            item_name: "Keyboard".to_string(),
            quantity: 1,
            created_at: Utc::now(),
        };

        let payload = encode_stream_payload("order.created", &order).unwrap();
        let entry = StreamEntry {
            id: "1-0".to_string(),
            fields: vec![StreamField {
                name: "payload".to_string(),
                value: payload,
            }],
        };

        let envelope: RedisStreamEnvelope<StreamPayload<Order>> =
            decode_stream_payload(&entry).unwrap();
        assert_eq!(envelope.event_id, "1-0");
        assert_eq!(envelope.payload.event_type, "order.created");
        assert_eq!(envelope.payload.payload.customer_id, "customer-1");
    }
}
