use redis::{FromRedisValue, RedisError, RedisResult, Value};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const ORDER_STREAM_KEY: &str = "orders:created";
pub const NOTIFICATION_STREAM_KEY: &str = "notifications:processed";
pub const ORDER_CONSUMER_GROUP: &str = "notification-workers";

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
    use crate::Order;
    use chrono::Utc;
    use uuid::Uuid;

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
