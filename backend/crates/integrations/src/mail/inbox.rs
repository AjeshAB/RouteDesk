//! What every way of receiving email has in common.

use async_trait::async_trait;

use super::{IncomingEmail, MailError};

/// How far a mailbox was read. Servers number the messages of a folder upwards,
/// and change `validity` in the rare case that they start again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MailboxPosition {
    /// The numbering that `last` belongs to.
    pub validity: u32,
    /// Number of the last message that was read.
    pub last: u32,
}

/// A message from a mailbox.
#[derive(Debug)]
pub struct FetchedEmail {
    /// Where the mailbox stands once this message is done.
    pub position: MailboxPosition,
    /// The message. Empty if it is too large or cannot be understood.
    pub email: Option<IncomingEmail>,
}

/// The next messages of a mailbox.
#[derive(Debug)]
pub struct FetchedEmails {
    /// The messages, oldest first. Empty once there are no more.
    pub emails: Vec<FetchedEmail>,
    /// Where the mailbox stands once all of them are done.
    pub position: MailboxPosition,
}

/// A mailbox that can be read.
#[async_trait]
pub trait Inbox: Send + Sync {
    /// Names the mailbox, to remember how far it was read.
    fn name(&self) -> &str;

    /// Fetches the next messages after `position`, and changes nothing in the
    /// mailbox. Without a position it only says where the mailbox ends now, so
    /// that old messages are left alone.
    async fn fetch(&self, position: Option<MailboxPosition>) -> Result<FetchedEmails, MailError>;
}
