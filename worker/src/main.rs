// use anyhow::Result;
use redis::Commands;
use tracing::{Level, info};
use tracing_subscriber;
use shared::OrderRequest;
use serde_json;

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

    //     loop {
    //         // if count >= 5 {
    //         //     return Ok(());
    //         // }

    //          let popdata: Option<(String, String)> = con.brpop("order_queue", 90000000.0).await?;
    //         let order_queue_data: Vec<String> = con.lrange("order_queue", 0, -1).await?;
    // //  let popdata: Option<(String, String)> = con.brpop("order_queue", 360000.0).await?;
    //         if order_queue_data.is_empty() {
    //             println!("No orders in queue");
    //         } else {
    //             println!("Orders in queue:");
    //             for (index, order) in order_queue_data.iter().enumerate() {
    //                 println!("  {}: {}", index + 1, order);
    //             }

    //         println!("-------");
    //         let popdata: Option<(String, String)> = con.brpop("order_queue", 90000000444444444.0).await?;
    //         println!("Popped: {:?}", popdata);
    //         }

    //         count += 1;
    //     }

    // Ok(())

    //  loop {
    // let order_queue_data = con.hgetall("order_queue").await?;
    // println!("Order: {:?}", order_queue_data);

    //  match con.hgetall("order_queue").await {
    //     Ok(res) => {
    //         let res: Vec<(String, String)> = res;

    //         for (key, value) in res {
    //             println!("{key}: {value}");
    //         }
    //         // >>> model: Deimos
    //         // >>> brand: Ergonom
    //         // >>> type: Enduro bikes
    //         // >>> price: 4972

    //         Ok(())
    //     },
    //     Err(e) => {
    //         println!("Error getting order_queue: {e}");
    //         Err(anyhow::anyhow!(e))
}

// let result: (String, String) = redis::cmd("BRPOP")
//     .arg(&["order_queue", "1"])
//     .query_async(&mut con)
//     .await?;

//   let mut conn = self.client.get_multiplexed_async_connection().await?;
// let order_json = serde_json::to_string(order)?;
// let _: () = conn.rpush(&self.queue_name, &order_json).await?;
// Ok(())

// println!("Result: {:?}", order_queue_data);
// match order_queue_data {
//     data => {
//         println!("Processing order: {:?}", data);
//     }
// }
// }

/*

#### Code Reference:


// Worker function to process orders from the queue
pub async fn order_worker(queue: &RedisQueue) -> Result<()> {
    println!("Starting order worker...");

    loop {
        match queue.pop_order().await {
            Ok(Some(order)) => {
                println!("Processing order: {:?}", order);

                // Simulate order processing
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

                // Here you would:
                // 1. Validate inventory
                // 2. Process payment
                // 3. Update database
                // 4. Send notifications

                println!("Order processed successfully: {}", order.user_id);
            }
            Ok(None) => {
                // No orders in queue, wait a bit
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            }
            Err(e) => {
                eprintln!("Error processing order: {}", e);
                tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
            }
        }
    }
}


--------
--------
// let _: () = con.set("key1", b"foo").await?;

    // redis::cmd("SET")
    //     .arg(&["key2", "bar"])
    //     .exec_async(&mut con)
    //     .await?;

    // let result: (String, String) = redis::cmd("MGET")
    //     .arg(&["key1", "key2"])
    //     .query_async(&mut con)
    //     .await?;

    println!("Result Worker: {:?}", result);
    // assert_eq!(result, Ok(("foo".to_string(), b"bar".to_string())));

    assert_eq!(result, ("foo".to_string(), "bar".to_string()));


---
---
pub async fn pop_order(&self) -> Result<Option<OrderRequest>> {
    let mut conn = self.client.get_multiplexed_async_connection().await?;
    let order_json: Option<String> = conn.lpop(&self.queue_name, None).await?;

    match order_json {
        Some(json) => {
            let order: OrderRequest = serde_json::from_str(&json)?;
            Ok(Some(order))
        }
        None => Ok(None),
    }
}

pub async fn get_queue_length(&self) -> Result<i64> {
    let mut conn = self.client.get_multiplexed_async_connection().await?;
    let length: i64 = conn.llen(&self.queue_name).await?;
    Ok(length)
}
*/
