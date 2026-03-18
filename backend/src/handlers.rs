use crate::state::AppState;
use anyhow::{Context, Result};
use axum::{
    Json,
    extract::{
        Path, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use serde::Serialize;
use shared::{
    CreateOrderRequest, CreateOrderResponse, ORDER_STREAM_KEY, Order, encode_stream_payload,
};
use uuid::Uuid;

#[derive(Serialize)]
pub struct ApiError {
    pub message: String,
}

pub async fn health() -> impl IntoResponse {
    StatusCode::OK
}

pub async fn create_order(
    State(state): State<AppState>,
    Json(request): Json<CreateOrderRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ApiError>)> {
    let order = Order::from_request(request);
    let notification = shared::NotificationRecord::pending_from_order(&order);

    state
        .orders
        .write()
        .await
        .insert(order.order_id, order.clone());
    state
        .notifications
        .write()
        .await
        .insert(order.order_id, notification.clone());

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

pub async fn get_order(
    Path(order_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<Json<Order>, (StatusCode, Json<ApiError>)> {
    let order = state
        .orders
        .read()
        .await
        .get(&order_id)
        .cloned()
        .ok_or_else(not_found_error)?;
    Ok(Json(order))
}

pub async fn get_notification(
    Path(order_id): Path<Uuid>,
    State(state): State<AppState>,
) -> Result<Json<shared::NotificationRecord>, (StatusCode, Json<ApiError>)> {
    let notification = state
        .notifications
        .read()
        .await
        .get(&order_id)
        .cloned()
        .ok_or_else(not_found_error)?;
    Ok(Json(notification))
}

pub async fn notifications_ws(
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
            maybe_message = receiver.next() => match maybe_message {
                Some(Ok(Message::Close(_))) | None => break,
                Some(Ok(Message::Ping(payload))) => {
                    if sender.send(Message::Pong(payload)).await.is_err() {
                        break;
                    }
                }
                Some(Ok(_)) => {}
                Some(Err(_)) => break,
            },
            broadcast_message = broadcast_receiver.recv() => {
                let Ok(event) = broadcast_message else { continue; };
                let Ok(payload) = serde_json::to_string(&event) else { continue; };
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

fn not_found_error() -> (StatusCode, Json<ApiError>) {
    (
        StatusCode::NOT_FOUND,
        Json(ApiError {
            message: "resource not found".to_string(),
        }),
    )
}

fn internal_error(error: anyhow::Error) -> (StatusCode, Json<ApiError>) {
    tracing::error!(?error, "request failed");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ApiError {
            message: "internal server error".to_string(),
        }),
    )
}
