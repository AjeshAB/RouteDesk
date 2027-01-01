//! Sending email.
//!
//! No real mail server is connected yet: [`LogMailer`] writes messages to the
//! log. To add SMTP, write an `SmtpMailer` in a new file here that implements
//! [`Mailer`], add its settings to `AppConfig`, and choose it in the API's
//! `main.rs`. No other code has to change.

mod log_mailer;
mod mailer;
mod memory_mailer;

pub use log_mailer::LogMailer;
pub use mailer::{Email, MailError, Mailer};
pub use memory_mailer::MemoryMailer;
