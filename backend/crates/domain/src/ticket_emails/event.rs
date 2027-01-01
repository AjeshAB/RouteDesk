//! What a customer can be emailed about.

use crate::shared::stored_enum;

stored_enum! {
    /// What a customer can be emailed about.
    pub enum TicketEmailEvent {
        /// Their new ticket has arrived.
        Received = "received",
        /// Staff added them to a ticket.
        Added = "added",
        /// Staff or a rule answered.
        Replied = "replied",
        /// The ticket is done.
        Closed = "closed",
    }
}

impl TicketEmailEvent {
    /// Every event.
    pub const ALL: [Self; 4] = [Self::Received, Self::Added, Self::Replied, Self::Closed];

    /// The placeholders that its text can use. `message` has to be the last one:
    /// they are filled in one after the other, and a customer's text may hold
    /// something that looks like another one.
    pub fn placeholders(self) -> &'static [&'static str] {
        const COMMON: [&str; 7] = [
            "ticket", "subject", "status", "project", "location", "link", "circuit",
        ];
        const WITH_MESSAGE: [&str; 8] = [
            "ticket", "subject", "status", "project", "location", "link", "circuit", "message",
        ];
        match self {
            Self::Replied => &WITH_MESSAGE,
            Self::Received | Self::Added | Self::Closed => &COMMON,
        }
    }
}
