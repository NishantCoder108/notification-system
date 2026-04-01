mod email;

use anyhow::{Context, Result, anyhow};
use email::{EmailSender, SmtpConfig, SmtpEmailSender};
use redis::Commands;
use shared::{EMAIL_QUEUE_NAME, EmailJob};
use tracing::{Level, error, info};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let client = redis::Client::open(redis_url).context("failed to create Redis client")?;
    let mut con = client
        .get_connection()
        .context("failed to create Redis connection")?;
    let sender = SmtpEmailSender::new(SmtpConfig::from_env()?)?;

    info!("Starting email worker...");

    loop {
        let payload = match con.brpop::<_, Option<[String; 2]>>(EMAIL_QUEUE_NAME, 0.0) {
            Ok(Some([_, payload])) => payload,
            Ok(None) => continue,
            Err(err) => {
                error!(error = %err, "Failed to read email job from Redis");
                continue;
            }
        };

        println!("Processing email job: {:?}", payload);
        match process_queue_payload(&sender, &payload) {
            Ok(job) => info!(order_id = %job.order_id, recipient = %job.email, "Email sent"),
            Err(err) => error!(error = %err, "Failed to process email job"),
        }
    }
}

fn deserialize_email_job(payload: &str) -> Result<EmailJob> {
    serde_json::from_str(payload)
        .map_err(|error| anyhow!("failed to deserialize email job: {}", error))
}

fn process_queue_payload(sender: &dyn EmailSender, payload: &str) -> Result<EmailJob> {
    let job = deserialize_email_job(payload)?;
    println!("Processing queue payload: {:?}", job);
    let result = sender.send(&job);
    println!("Processing queue payload result: {:?}", result);
    result.map_err(|err| anyhow!("failed to send email: {}", err))?;
    Ok(job)
}

#[cfg(test)]
mod tests {
    use super::{deserialize_email_job, process_queue_payload};
    use crate::email::EmailSender;
    use anyhow::{Result, anyhow};
    use shared::EmailJob;
    use std::sync::Mutex;

    struct MockSender {
        should_fail: bool,
        sent_jobs: Mutex<Vec<EmailJob>>,
    }

    impl MockSender {
        fn new(should_fail: bool) -> Self {
            Self {
                should_fail,
                sent_jobs: Mutex::new(Vec::new()),
            }
        }
    }

    impl EmailSender for MockSender {
        fn send(&self, job: &EmailJob) -> Result<()> {
            if self.should_fail {
                return Err(anyhow!("smtp send failed"));
            }

            self.sent_jobs.lock().unwrap().push(job.clone());
            Ok(())
        }
    }

    fn email_job_json() -> String {
        serde_json::json!({
            "order_id": "order-123",
            "email": "customer@example.com",
            "subject": "Order created: order-123",
            "body": "Body"
        })
        .to_string()
    }

    #[test]
    fn deserialize_email_job_rejects_invalid_json() {
        let error = deserialize_email_job("{not-json").expect_err("payload should fail");

        assert!(
            error
                .to_string()
                .contains("failed to deserialize email job")
        );
    }

    #[test]
    fn process_queue_payload_sends_email_job() {
        let sender = MockSender::new(false);
        let job = process_queue_payload(&sender, &email_job_json()).expect("job should process");

        assert_eq!(job.order_id, "order-123");
        assert_eq!(sender.sent_jobs.lock().unwrap().len(), 1);
    }

    #[test]
    fn process_queue_payload_returns_send_errors() {
        let sender = MockSender::new(true);
        let error =
            process_queue_payload(&sender, &email_job_json()).expect_err("send should fail");

        assert!(error.to_string().contains("smtp send failed"));
    }
}
