use anyhow::Result;
use redis::{AsyncCommands, Client, aio::MultiplexedConnection};
use shared::EmailJob;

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
    pub async fn push_email_job(&self, job: &EmailJob) -> Result<()> {
        let mut client = self.client.clone();
        let job_json = serde_json::to_string(job)?;
        let _: () = client.lpush(&self.queue_name, job_json).await?;
        Ok(())
    }
}
