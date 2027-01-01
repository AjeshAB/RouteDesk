//! A mailer for tests that keeps messages so they can be inspected.

use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;

use super::{Email, MailError, Mailer};

/// Remembers every message it is given.
#[derive(Debug, Default)]
pub struct MemoryMailer {
    sent: Mutex<Vec<Email>>,
    refusal: Mutex<Option<MailError>>,
}

impl MemoryMailer {
    /// Copies of the messages so far, oldest first.
    pub fn sent(&self) -> Vec<Email> {
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Refuses every message from now on, or takes them again.
    pub fn refuse(&self, error: Option<MailError>) {
        *self.refusal.lock().unwrap_or_else(PoisonError::into_inner) = error;
    }
}

#[async_trait]
impl Mailer for MemoryMailer {
    async fn send(&self, email: Email) -> Result<(), MailError> {
        let refusal = self.refusal.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(error) = refusal.clone() {
            return Err(error);
        }
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(email);
        Ok(())
    }

    fn sender(&self) -> Option<&str> {
        Some("support@routedesk.test")
    }
}
