//! Whether an email went out or came in.

use crate::shared::stored_enum;

stored_enum! {
    /// Whether an email went out or came in.
    pub enum MailDirection {
        /// RouteDesk sent it, or will.
        Sent = "sent",
        /// RouteDesk read it in the mailbox of the helpdesk.
        Received = "received",
    }
}
