use shared::{OrderRequest};
use anyhow::{Ok, Result};
use redis::{AsyncCommands, Client, aio::MultiplexedConnection};

pub struct RedisQueue {
    client: MultiplexedConnection,
    queue_name: String,
}

impl RedisQueue {
    pub async fn new(redis_url: &str, queue_name: &str) -> Result<Self> {
        let client = Client::open(redis_url)?;
        let con = client.get_multiplexed_async_connection().await?;
        Ok(Self {
            client: con,
            queue_name: queue_name.to_string(),
        })
    }

    // pub async fn set_item(&self, item_name: &str) -> Result<()> {
    //     // let mut con = self.client.get_multiplexed_async_connection().await?;
    //     redis::cmd("SET")
    //         .arg(&["key2", item_name])
    //         .exec_async( self.client)
    //         .await?;

    //     Ok(())
    // }
    pub async fn push_order(&self, order: &OrderRequest) -> Result<()> {
        // let mut conn = self.client.get_multiplexed_async_connection().await?;
        // let order_json = serde_json::to_string(order)?;
        // let _: () = &self.client.lpush(&self.queue_name, &order_json).await?;
        // Ok(())
        let mut client = self.client.clone();
        let order_json = serde_json::to_string(order)?;
        let _: () = client.lpush(&self.queue_name, order_json).await?;
        Ok(())
    }

    // pub async fn pop_order(&self) -> Result<Option<OrderRequest>> {
    //     let mut conn = self.client.get_multiplexed_async_connection().await?;
    //     let order_json: Option<String> = conn.lpop(&self.queue_name, None).await?;

    //     match order_json {
    //         Some(json) => {
    //             let order: OrderRequest = serde_json::from_str(&json)?;
    //             Ok(Some(order))
    //         }
    //         None => Ok(None),
    //     }
    // }

    // pub async fn get_queue_length(&self) -> Result<i64> {
    //     let mut conn = self.client.get_multiplexed_async_connection().await?;
    //     let length: i64 = conn.llen(&self.queue_name).await?;
    //     Ok(length)
    // }
}

// Worker function to process orders from the queue
// pub async fn order_worker(queue: &RedisQueue) -> Result<()> {
//     println!("Starting order worker...");

//     loop {
//         match queue.pop_order().await {
//             Ok(Some(order)) => {
//                 println!("Processing order: {:?}", order);

//                 // Simulate order processing
//                 tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

//                 // Here you would:
//                 // 1. Validate inventory
//                 // 2. Process payment
//                 // 3. Update database
//                 // 4. Send notifications

//                 println!("Order processed successfully: {}", order.user_id);
//             }
//             Ok(None) => {
//                 // No orders in queue, wait a bit
//                 tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
//             }
//             Err(e) => {
//                 eprintln!("Error processing order: {}", e);
//                 tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
//             }
//         }
//     }
// }
