//! Sending and receiving email.
//!
//! [`Mailer`] sends: [`SmtpMailer`] through a mail server, [`LogMailer`] into the
//! log while none is set up. [`Inbox`] receives: [`ImapInbox`] reads a mailbox.
//! The memory versions are for tests.

mod imap_inbox;
mod inbox;
mod incoming_email;
mod log_mailer;
mod mailer;
mod memory_inbox;
mod memory_mailer;
mod smtp_mailer;

pub use imap_inbox::ImapInbox;
pub use inbox::{FetchedEmail, FetchedEmails, Inbox, MailboxPosition};
pub use incoming_email::{Attachment, IncomingEmail};
pub use log_mailer::LogMailer;
pub use mailer::{Email, MailError, Mailer};
pub use memory_inbox::MemoryInbox;
pub use memory_mailer::MemoryMailer;
pub use smtp_mailer::SmtpMailer;
