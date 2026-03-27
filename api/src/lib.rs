use std::{collections::HashMap, sync::Mutex};
use shared::OrderRequest;
pub mod handlers;
pub mod queue;

pub use handlers::*;
pub use queue::*;

pub struct AppState {
    pub db: Mutex<HashMap<String, OrderRequest>>,
    pub queue: crate::queue::RedisQueue,
}
