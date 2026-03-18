use shared::{NotificationEvent, NotificationRecord, Order};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{RwLock, broadcast};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub orders: Arc<RwLock<HashMap<Uuid, Order>>>,
    pub notifications: Arc<RwLock<HashMap<Uuid, NotificationRecord>>>,
    pub redis_client: redis::Client,
    pub ws_broadcast: broadcast::Sender<NotificationEvent>,
}
