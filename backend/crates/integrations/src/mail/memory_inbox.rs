//! A mailbox for tests.

use std::sync::{Mutex, PoisonError};

use async_trait::async_trait;

use super::{FetchedEmail, FetchedEmails, Inbox, IncomingEmail, MailError, MailboxPosition};

/// Holds messages as mail servers pass them on.
#[derive(Debug, Default)]
pub struct MemoryInbox {
    messages: Mutex<Vec<Vec<u8>>>,
}

impl MemoryInbox {
    /// Puts a message into the mailbox.
    pub fn deliver(&self, message: impl Into<Vec<u8>>) {
        self.messages
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(message.into());
    }
}

#[async_trait]
impl Inbox for MemoryInbox {
    fn name(&self) -> &str {
        "memory"
    }

    async fn fetch(&self, position: Option<MailboxPosition>) -> Result<FetchedEmails, MailError> {
        let messages = self.messages.lock().unwrap_or_else(PoisonError::into_inner);
        let at = |last: usize| MailboxPosition {
            validity: 1,
            last: u32::try_from(last).unwrap_or(u32::MAX),
        };
        let start = position.map_or(messages.len(), |position| position.last as usize);
        let emails = messages.iter().enumerate().skip(start);
        Ok(FetchedEmails {
            emails: emails
                .map(|(index, message)| FetchedEmail {
                    position: at(index + 1),
                    email: IncomingEmail::read(message),
                })
                .collect(),
            position: at(messages.len()),
        })
    }
}
