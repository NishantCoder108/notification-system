use anyhow::{Context, Result, anyhow};
use lettre::{
    Message, SmtpTransport, Transport, message::Mailbox,
    transport::smtp::authentication::Credentials,
};
use shared::EmailJob;
use std::env;

pub trait EmailSender: Send + Sync {
    fn send(&self, job: &EmailJob) -> Result<()>;
}

#[derive(Debug)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from_email: String,
    pub from_name: Option<String>,
}

impl SmtpConfig {
    pub fn from_env() -> Result<Self> {
        Self::from_reader(|key| env::var(key).ok())
    }

    fn from_reader<F>(mut read_var: F) -> Result<Self>
    where
        F: FnMut(&str) -> Option<String>,
    {
        let host = read_required_var(&mut read_var, "SMTP_HOST")?;
        let port = read_required_var(&mut read_var, "SMTP_PORT")?
            .parse::<u16>()
            .context("SMTP_PORT must be a valid u16")?;
        let username = read_required_var(&mut read_var, "SMTP_USERNAME")?;
        let password = read_required_var(&mut read_var, "SMTP_PASSWORD")?;
        let from_email = read_required_var(&mut read_var, "SMTP_FROM_EMAIL")?;
        let from_name = read_var("SMTP_FROM_NAME").and_then(trim_to_option);

        Ok(Self {
            host,
            port,
            username,
            password,
            from_email,
            from_name,
        })
    }
}

pub struct SmtpEmailSender {
    transport: SmtpTransport,
    from_mailbox: Mailbox,
}

impl SmtpEmailSender {
    pub fn new(config: SmtpConfig) -> Result<Self> {
        let credentials = Credentials::new(config.username, config.password);
        let transport = SmtpTransport::starttls_relay(&config.host)
            .with_context(|| format!("failed to build SMTP relay for {}", config.host))?
            // .port(config.port)
            .credentials(credentials)
            .build();

        let from_mailbox = mailbox_from_parts(config.from_email, config.from_name)?;

        Ok(Self {
            transport,
            from_mailbox,
        })
    }
}

impl EmailSender for SmtpEmailSender {
    fn send(&self, job: &EmailJob) -> Result<()> {
        let email = Message::builder()
            .from(self.from_mailbox.clone())
            .to(mailbox_from_parts(job.email.clone(), None)?)
            .subject(&job.subject)
            .body(job.body.clone())
            .context("failed to build email message")?;

        println!("Sending email: {:?}", email);
        // This line tries to send the email message. If it fails, it adds extra error context.
        // However, no value is returned from `send`; errors are propagated as Rust errors (via anyhow crate).
        // To help with debugging, you can capture the result and explicitly log any error details.

        let send_result = self
            .transport
            .send(&email)
            .with_context(|| format!("failed to send email for order {}", job.order_id));
        if let Err(ref err) = send_result {
            eprintln!(
                "Error while sending email for order {}: {:?}",
                job.order_id, err
            );
        }
        send_result?;
        println!("Email sent successfully");
        Ok(())
    }
}

fn read_required_var<F>(read_var: &mut F, key: &str) -> Result<String>
where
    F: FnMut(&str) -> Option<String>,
{
    read_var(key)
        .and_then(trim_to_option)
        .ok_or_else(|| anyhow!("missing required environment variable {}", key))
}

fn trim_to_option(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn mailbox_from_parts(email: String, name: Option<String>) -> Result<Mailbox> {
    let address = email
        .parse()
        .with_context(|| format!("invalid email address {}", email))?;

    Ok(Mailbox::new(name, address))
}

#[cfg(test)]
mod tests {
    use super::SmtpConfig;
    use std::collections::HashMap;

    #[test]
    fn smtp_config_reads_required_values() {
        let values = HashMap::from([
            ("SMTP_HOST", "smtp.example.com".to_string()),
            ("SMTP_PORT", "587".to_string()),
            ("SMTP_USERNAME", "user".to_string()),
            ("SMTP_PASSWORD", "secret".to_string()),
            ("SMTP_FROM_EMAIL", "noreply@example.com".to_string()),
            ("SMTP_FROM_NAME", "Order Bot".to_string()),
        ]);

        let config =
            SmtpConfig::from_reader(|key| values.get(key).cloned()).expect("config should load");

        assert_eq!(config.host, "smtp.example.com");
        assert_eq!(config.port, 587);
        assert_eq!(config.username, "user");
        assert_eq!(config.password, "secret");
        assert_eq!(config.from_email, "noreply@example.com");
        assert_eq!(config.from_name.as_deref(), Some("Order Bot"));
    }

    #[test]
    fn smtp_config_requires_port() {
        let values = HashMap::from([
            ("SMTP_HOST", "smtp.example.com".to_string()),
            ("SMTP_USERNAME", "user".to_string()),
            ("SMTP_PASSWORD", "secret".to_string()),
            ("SMTP_FROM_EMAIL", "noreply@example.com".to_string()),
        ]);

        let error =
            SmtpConfig::from_reader(|key| values.get(key).cloned()).expect_err("port should fail");

        assert!(error.to_string().contains("SMTP_PORT"));
    }
}
