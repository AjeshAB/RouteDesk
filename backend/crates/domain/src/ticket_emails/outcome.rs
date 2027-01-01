//! What became of an email that came in.

use crate::shared::stored_enum;

stored_enum! {
    /// What became of an email that came in.
    pub enum IncomingOutcome {
        /// It is a new ticket.
        Ticket = "ticket",
        /// It is an answer in a ticket.
        Reply = "reply",
        /// A colleague wrote it, so it is an internal note.
        Note = "note",
        /// A program sent it, such as a holiday notice. Left alone.
        Automatic = "automatic",
        /// The sender is not known, and only known people can raise tickets.
        UnknownSender = "unknown_sender",
        /// The role of the sender does not let them raise tickets.
        NotAllowed = "not_allowed",
        /// It is too large, or cannot be understood.
        Unreadable = "unreadable",
    }
}
