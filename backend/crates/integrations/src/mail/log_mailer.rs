//! A stand-in for a mail server that writes messages to the log.

use async_trait::async_trait;

use super::{Email, MailError, Mailer};

/// Writes every message to the program's log instead of sending it.
///
/// For development only. Messages include password reset links, so anyone who
/// can read the log could use them.
#[derive(Debug, Default)]
pub struct LogMailer;

#[async_trait]
impl Mailer for LogMailer {
    async fn send(&self, email: Email) -> Result<(), MailError> {
        tracing::info!(
            "email not sent, written to the log instead\nTo: {}\nSubject: {}\n\n{}",
            email.to,
            email.subject,
            email.body
        );
        Ok(())
    }

    fn sender(&self) -> Option<&str> {
        None
    }
}
