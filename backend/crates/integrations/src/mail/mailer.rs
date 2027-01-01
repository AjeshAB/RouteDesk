//! What every way of sending email has in common.

use async_trait::async_trait;

/// A plain text message to one person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email {
    /// Recipient address.
    pub to: String,
    /// Subject line.
    pub subject: String,
    /// Plain text body.
    pub body: String,
}

/// The message could not be handed over for delivery.
#[derive(Debug, thiserror::Error)]
#[error("email could not be sent: {0}")]
pub struct MailError(pub String);

/// Something that can send email.
#[async_trait]
pub trait Mailer: Send + Sync {
    /// Hands a message over for delivery.
    async fn send(&self, email: Email) -> Result<(), MailError>;
}
