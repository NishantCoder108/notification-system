use redis::Commands;
use serde_json;
use shared::OrderRequest;
use tracing::{Level, info};
use tracing_subscriber;

#[tokio::main]
async fn main() -> redis::RedisResult<()> {
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let client = redis::Client::open(redis_url)?;
    let mut con = client.get_connection()?;

    info!("Starting order worker...");

    loop {
        let res: (String, String) = con.brpop("order_queue", 0.0)?;
        // println!("Worker task: KEY = {:?}, VALUE = {:?}", res.0, res.1);

        let order: OrderRequest = serde_json::from_str(&res.1).unwrap_or_else(|e| {
            println!("Failed to parse order: {}", e);
            OrderRequest {
                user_id: String::new(),
                product_id: String::new(),
                quantity: 0,
                payment: shared::PaymentStatus::INITIATED,
            }
        });
        println!("Parsed order: {:?}", order);
    }
}
