use anyhow::{Context, Result};
use chrono::Utc;
use shared::{
    AppConfig, NotificationEvent, NotificationStatus, ORDER_CONSUMER_GROUP, ORDER_STREAM_KEY,
    Order, RedisStreamEnvelope, StreamEntry, StreamPayload, encode_stream_payload,
};
use tokio::time::{Duration, sleep};
use tracing::{error, info, warn};
use uuid::Uuid;

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();

    let config = AppConfig::from_env();
    let redis_client = redis::Client::open(config.redis_url.clone())
        .context("failed to create Redis client for worker")?;

    ensure_consumer_group(&redis_client).await?;

    info!(worker = %config.worker_name, "worker started");
    run_worker(redis_client, config.worker_name).await
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "worker=info,shared=info".to_string()),
        )
        .with_target(false)
        .compact()
        .init();
}

async fn ensure_consumer_group(redis_client: &redis::Client) -> Result<()> {
    let mut connection = redis_client
        .get_multiplexed_async_connection()
        .await
        .context("failed to connect to Redis while creating consumer group")?;

    let result: redis::RedisResult<String> = redis::cmd("XGROUP")
        .arg("CREATE")
        .arg(ORDER_STREAM_KEY)
        .arg(ORDER_CONSUMER_GROUP)
        .arg("0")
        .arg("MKSTREAM")
        .query_async(&mut connection)
        .await;

    match result {
        Ok(_) => Ok(()),
        Err(error) if error.code() == Some("BUSYGROUP") => Ok(()),
        Err(error) => Err(error).context("failed to create Redis consumer group"),
    }
}

async fn run_worker(redis_client: redis::Client, worker_name: String) -> Result<()> {
    let mut connection = redis_client
        .get_multiplexed_async_connection()
        .await
        .context("failed to connect to Redis for worker loop")?;

    loop {
        let reply: Option<Vec<(String, Vec<StreamEntry>)>> = redis::cmd("XREADGROUP")
            .arg("GROUP")
            .arg(ORDER_CONSUMER_GROUP)
            .arg(&worker_name)
            .arg("COUNT")
            .arg(10)
            .arg("BLOCK")
            .arg(5000)
            .arg("STREAMS")
            .arg(ORDER_STREAM_KEY)
            .arg(">")
            .query_async(&mut connection)
            .await
            .context("failed to consume order stream")?;

        let Some(streams) = reply else {
            continue;
        };

        for (_, entries) in streams {
            for entry in entries {
                match process_entry(&redis_client, &worker_name, &entry).await {
                    Ok(_) => {
                        let _: i64 = redis::cmd("XACK")
                            .arg(ORDER_STREAM_KEY)
                            .arg(ORDER_CONSUMER_GROUP)
                            .arg(&entry.id)
                            .query_async(&mut connection)
                            .await
                            .context("failed to acknowledge Redis stream entry")?;
                    }
                    Err(error) => {
                        error!(?error, stream_id = %entry.id, "failed to process stream entry");
                    }
                }
            }
        }
    }
}

async fn process_entry(
    redis_client: &redis::Client,
    worker_name: &str,
    entry: &StreamEntry,
) -> Result<()> {
    let envelope: RedisStreamEnvelope<StreamPayload<Order>> =
        shared::decode_stream_payload(entry).context("failed to decode order event")?;

    if envelope.payload.event_type != "order.created" {
        warn!(event_type = %envelope.payload.event_type, "skipping unsupported event type");
        return Ok(());
    }

    let order = envelope.payload.payload;
    sleep(Duration::from_millis(300)).await;

    let event = NotificationEvent {
        notification_id: Uuid::new_v4(),
        order_id: order.order_id,
        customer_id: order.customer_id.clone(),
        customer_email: order.customer_email.clone(),
        status: NotificationStatus::Delivered,
        message: format!(
            "Notification delivered for order {} ({} x {})",
            order.order_id, order.quantity, order.item_name
        ),
        processed_at: Utc::now(),
        delivery_channels: vec!["websocket".to_string(), "email".to_string()],
        worker_name: worker_name.to_string(),
        error: None,
    };

    publish_notification_event(redis_client, &event).await?;
    info!(order_id = %order.order_id, worker = worker_name, "notification processed");
    Ok(())
}

async fn publish_notification_event(
    redis_client: &redis::Client,
    event: &NotificationEvent,
) -> Result<()> {
    let payload = encode_stream_payload("notification.processed", event)
        .context("failed to serialize notification event payload")?;

    let mut connection = redis_client
        .get_multiplexed_async_connection()
        .await
        .context("failed to connect to Redis for notification publish")?;

    let _: String = redis::cmd("XADD")
        .arg(shared::NOTIFICATION_STREAM_KEY)
        .arg("*")
        .arg("payload")
        .arg(payload)
        .query_async(&mut connection)
        .await
        .context("failed to append notification event to Redis stream")?;

    Ok(())
}
