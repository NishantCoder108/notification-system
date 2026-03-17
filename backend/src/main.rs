use anyhow::{Context, Result};
use axum::{
    Json, Router,
    extract::{
        Path, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use futures::{SinkExt, StreamExt};
use serde::Serialize;
use shared::{
    AppConfig, CreateOrderRequest, CreateOrderResponse, NotificationEvent, NotificationRecord,
    NotificationStatus, ORDER_STREAM_KEY, Order, RedisStreamEnvelope, StreamEntry, StreamPayload,
    encode_stream_payload,
};
use std::{collections::HashMap, net::SocketAddr, sync::Arc};
use tokio::sync::{RwLock, broadcast};
use tower_http::trace::TraceLayer;
use tracing::{error, info};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    orders: Arc<RwLock<HashMap<Uuid, Order>>>,
    notifications: Arc<RwLock<HashMap<Uuid, NotificationRecord>>>,
    redis_client: redis::Client,
    ws_broadcast: broadcast::Sender<NotificationEvent>,
}

#[derive(Serialize)]
struct ApiError {
    message: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();

    let config = AppConfig::from_env();
    let redis_client = redis::Client::open(config.redis_url.clone())
        .context("failed to create Redis client for backend")?;
    let (ws_broadcast, _) = broadcast::channel(512);

    let state = AppState {
        orders: Arc::new(RwLock::new(HashMap::new())),
        notifications: Arc::new(RwLock::new(HashMap::new())),
        redis_client: redis_client.clone(),
        ws_broadcast,
    };

    let event_state = state.clone();
    tokio::spawn(async move {
        if let Err(error) = consume_notification_events(event_state).await {
            error!(?error, "notification event consumer stopped");
        }
    });

    let app = Router::new()
        .route("/health", get(health))
        .route("/orders", post(create_order))
        .route("/orders/{order_id}", get(get_order))
        .route("/notifications/{order_id}", get(get_notification))
        .route("/ws/notifications", get(notifications_ws))
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    let address: SocketAddr = format!("{}:{}", config.backend_host, config.backend_port)
        .parse()
        .context("invalid backend socket address")?;

    info!(%address, "backend listening");
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .context("failed to bind backend listener")?;
    axum::serve(listener, app)
        .await
        .context("backend server stopped unexpectedly")?;

    Ok(())
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "backend=info,shared=info,tower_http=info".to_string()),
        )
        .with_target(false)
        .compact()
        .init();
}

async fn health() -> impl IntoResponse {
    StatusCode::OK
}

async fn create_order(
    State(state): State<AppState>,
    Json(request): Json<CreateOrderRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ApiError>)> {
    let order = Order::from_request(request);
    let notification = NotificationRecord::pending_from_order(&order);

    {
        let mut orders = state.orders.write().await;
        orders.insert(order.order_id, order.clone());
    }

    {
        let mut notifications = state.notifications.write().await;
        notifications.insert(order.order_id, notification.clone());
    }

    publish_order_event(&state.redis_client, &order)
        .await
        .map_err(internal_error)?;

    Ok((
        StatusCode::CREATED,
        Json(CreateOrderResponse {
            order,
            notification,
        }),
    ))
}

async fn get_order(
    Path(order_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<Json<Order>, (StatusCode, Json<ApiError>)> {
    let orders = state.orders.read().await;
    let order = orders.get(&order_id).cloned().ok_or_else(not_found_error)?;
    Ok(Json(order))
}

async fn get_notification(
    Path(order_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<Json<NotificationRecord>, (StatusCode, Json<ApiError>)> {
    let notifications = state.notifications.read().await;
    let notification = notifications
        .get(&order_id)
        .cloned()
        .ok_or_else(not_found_error)?;
    Ok(Json(notification))
}

async fn notifications_ws(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut broadcast_receiver = state.ws_broadcast.subscribe();

    loop {
        tokio::select! {
            maybe_message = receiver.next() => {
                match maybe_message {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Ping(payload))) => {
                        if sender.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
            broadcast_message = broadcast_receiver.recv() => {
                let Ok(event) = broadcast_message else {
                    continue;
                };

                let payload = match serde_json::to_string(&event) {
                    Ok(payload) => payload,
                    Err(error) => {
                        error!(?error, "failed to serialize websocket event");
                        continue;
                    }
                };

                if sender.send(Message::Text(payload.into())).await.is_err() {
                    break;
                }
            }
        }
    }
}

async fn publish_order_event(redis_client: &redis::Client, order: &Order) -> Result<()> {
    let payload = encode_stream_payload("order.created", order)
        .context("failed to serialize order event payload")?;

    let mut connection = redis_client
        .get_multiplexed_async_connection()
        .await
        .context("failed to connect to Redis for order publish")?;

    let _: String = redis::cmd("XADD")
        .arg(ORDER_STREAM_KEY)
        .arg("*")
        .arg("payload")
        .arg(payload)
        .query_async(&mut connection)
        .await
        .context("failed to append order event to Redis stream")?;

    Ok(())
}

async fn consume_notification_events(state: AppState) -> Result<()> {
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
            .arg(shared::NOTIFICATION_STREAM_KEY)
            .arg(&last_id)
            .query_async(&mut connection)
            .await
            .context("failed to read notification events from Redis")?;

        let Some(streams) = reply else {
            continue;
        };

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

fn not_found_error() -> (StatusCode, Json<ApiError>) {
    (
        StatusCode::NOT_FOUND,
        Json(ApiError {
            message: "resource not found".to_string(),
        }),
    )
}

fn internal_error(error: anyhow::Error) -> (StatusCode, Json<ApiError>) {
    error!(?error, "request failed");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ApiError {
            message: "internal server error".to_string(),
        }),
    )
}
