//! The mail log: one line for every email that RouteDesk sends or reads, with what
//! became of it. Administrators use it to find an email that seems lost.

mod direction;
mod filter;
mod kind;
mod record;
mod status;

pub use direction::MailDirection;
pub use filter::MailLogFilter;
pub use kind::MailKind;
pub use record::{MailLog, MailLogSummary};
pub use status::{MailLogStatus, MailTry};

/// How long a line is kept. Long enough to answer "did the customer get our reply
/// last month?", short enough that addresses do not pile up for ever.
pub const KEEP_DAYS: i32 = 90;
