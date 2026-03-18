use crate::state::AppState;
use anyhow::{Context, Result};
use shared::{
    NOTIFICATION_STREAM_KEY, NotificationEvent, NotificationRecord, NotificationStatus,
    RedisStreamEnvelope, StreamEntry, StreamPayload,
};

pub async fn consume_notification_events(state: AppState) -> Result<()> {
    let mut connection = state
        .redis_client
        .get_multiplexed_async_connection()
        .await
        .context("failed to connect to Redis for notification event consumer")?;
    let mut last_id = "$".to_string();

    loop {
        let reply: Option<Vec<(String, Vec<StreamEntry>)>> = redis::cmd("XREAD")
            .arg("BLOCK")
            .arg(5000)
            .arg("STREAMS")
            .arg(NOTIFICATION_STREAM_KEY)
            .arg(&last_id)
            .query_async(&mut connection)
            .await
            .context("failed to read notification events from Redis")?;

        let Some(streams) = reply else { continue };
        for (_, entries) in streams {
            for entry in entries {
                last_id = entry.id.clone();
                let envelope: RedisStreamEnvelope<StreamPayload<NotificationEvent>> =
                    shared::decode_stream_payload(&entry)
                        .context("failed to decode notification event payload")?;
                apply_notification_event(&state, envelope.payload.payload).await;
            }
        }
    }
}

async fn apply_notification_event(state: &AppState, event: NotificationEvent) {
    let mut notifications = state.notifications.write().await;
    let record = notifications
        .entry(event.order_id)
        .or_insert_with(|| NotificationRecord {
            notification_id: event.notification_id,
            order_id: event.order_id,
            customer_id: event.customer_id.clone(),
            customer_email: event.customer_email.clone(),
            status: NotificationStatus::Pending,
            message: event.message.clone(),
            created_at: event.processed_at,
            processed_at: None,
            delivery_channels: Vec::new(),
            error: None,
        });

    record.notification_id = event.notification_id;
    record.status = event.status.clone();
    record.message = event.message.clone();
    record.processed_at = Some(event.processed_at);
    record.delivery_channels = event.delivery_channels.clone();
    record.error = event.error.clone();

    let _ = state.ws_broadcast.send(event);
}
