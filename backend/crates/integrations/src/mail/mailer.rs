//! What every way of sending email has in common.

use async_trait::async_trait;
use uuid::Uuid;

/// A message to one person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email {
    /// Recipient address.
    pub to: String,
    /// Subject line.
    pub subject: String,
    /// Plain text body.
    pub body: String,
    /// The same with a layout, for mail programs that show it.
    pub html: Option<String>,
    /// Becomes part of the `Message-ID`. Answers quote it, which tells what they
    /// answer.
    pub id: Uuid,
    /// The `Message-ID`s of what was written before, oldest first, so that mail
    /// programs show one conversation.
    pub earlier: Vec<String>,
    /// Whether nobody wrote it. Tells other programs not to answer by themselves.
    pub is_automatic: bool,
}

impl Email {
    /// A message that RouteDesk sends by itself and that starts a conversation.
    pub fn automatic(to: String, subject: String, body: String) -> Self {
        Self {
            to,
            subject,
            body,
            html: None,
            id: Uuid::now_v7(),
            earlier: Vec::new(),
            is_automatic: true,
        }
    }
}

/// A mail server could not be used, or refused something.
#[derive(Debug, Clone, thiserror::Error)]
#[error("{reason}")]
pub struct MailError {
    /// What the server or the connection said. Never holds an address of a
    /// recipient, so it can be logged.
    pub reason: String,
    /// Whether trying again is pointless, such as for an address that does not
    /// exist.
    pub is_final: bool,
}

impl MailError {
    /// Something that may work later.
    pub fn for_now(reason: impl ToString) -> Self {
        Self {
            reason: reason.to_string(),
            is_final: false,
        }
    }
}

/// Something that can send email.
#[async_trait]
pub trait Mailer: Send + Sync {
    /// Hands a message over for delivery.
    async fn send(&self, email: Email) -> Result<(), MailError>;

    /// The address that messages come from. Empty if none are really sent.
    fn sender(&self) -> Option<&str>;
}
