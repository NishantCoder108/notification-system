// use api::queue::{RedisQueue, order_worker};
use anyhow::Result;
use redis::AsyncCommands;
use tracing::{Level, info};
use tracing_subscriber;
// #[tokio::main]
// async fn main() -> Result<()> {
//     tracing_subscriber::fmt()
//         .with_max_level(Level::INFO)
//         .init();

//     let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
//     let queue = RedisQueue::new(&redis_url, "order_queue")?;

//     info!("Starting order worker...");

//     // Start the worker
//     order_worker(&queue).await
// }

#[tokio::main]
async fn main() -> redis::RedisResult<()> {
    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let client = redis::Client::open(redis_url).unwrap();
    let mut con = client.get_multiplexed_async_connection().await?;

    let _: () = con.set("key1", b"foo").await?;

    redis::cmd("SET")
        .arg(&["key2", "bar"])
        .exec_async(&mut con)
        .await?;

    let result: (String, String) = redis::cmd("MGET")
        .arg(&["key1", "key2"])
        .query_async(&mut con)
        .await?;

    println!("Result Worker: {:?}", result);
    // assert_eq!(result, Ok(("foo".to_string(), b"bar".to_string())));

    assert_eq!(result, ("foo".to_string(), "bar".to_string()));
    Ok(())
}
