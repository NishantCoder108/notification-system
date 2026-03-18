use std::env;
use uuid::Uuid;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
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
