use std::{collections::HashMap, sync::Mutex};

pub mod handlers;
pub mod queue;

pub use handlers::*;
pub use queue::*;

pub struct AppState {
    pub db: Mutex<HashMap<String, crate::handlers::api::OrderRequest>>,
    pub queue: crate::queue::RedisQueue,
}
