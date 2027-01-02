//! Where an email stands.

use crate::shared::stored_enum;

stored_enum! {
    /// Where an email stands.
    pub enum MailLogStatus {
        /// Waits to be sent, for the first time or again after a problem.
        Queued = "queued",
        /// The mail server took it.
        Sent = "sent",
        /// Given up: tried too often, or the mail server refused it for good.
        Failed = "failed",
        /// Not needed any more before it went out, such as when an address was
        /// taken off a ticket.
        Cancelled = "cancelled",
        /// Came in and was read.
        Received = "received",
    }
}

/// What came of one try to send an email.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailTry<'a> {
    /// The mail server took it.
    Sent,
    /// It was refused. `given_up` says whether it will be tried again.
    Refused {
        /// What the mail server said. Never holds an address.
        problem: &'a str,
        /// Whether there will be no more tries.
        given_up: bool,
    },
}

impl<'a> MailTry<'a> {
    /// Where the email stands after this try.
    pub fn status(self) -> MailLogStatus {
        match self {
            Self::Sent => MailLogStatus::Sent,
            Self::Refused { given_up: true, .. } => MailLogStatus::Failed,
            Self::Refused {
                given_up: false, ..
            } => MailLogStatus::Queued,
        }
    }

    /// What the mail server said, if it refused.
    pub fn problem(self) -> Option<&'a str> {
        match self {
            Self::Sent => None,
            Self::Refused { problem, .. } => Some(problem),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_email_waits_until_it_is_given_up() {
        let refused = |given_up| MailTry::Refused {
            problem: "mailbox full",
            given_up,
        };
        assert_eq!(MailTry::Sent.status(), MailLogStatus::Sent);
        assert_eq!(refused(false).status(), MailLogStatus::Queued);
        assert_eq!(refused(true).status(), MailLogStatus::Failed);
        assert_eq!(refused(true).problem(), Some("mailbox full"));
        assert_eq!(MailTry::Sent.problem(), None);
    }
}
