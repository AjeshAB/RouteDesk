//! What an email was for.

use crate::shared::stored_enum;

stored_enum! {
    /// What an email was for, which tells where it came from in RouteDesk.
    pub enum MailKind {
        /// About a ticket: to a customer, or from one into the helpdesk mailbox.
        Ticket = "ticket",
        /// An alert, such as a link that is down.
        Alert = "alert",
        /// A scheduled email report.
        Report = "report",
        /// A link to choose a new password.
        PasswordReset = "password_reset",
        /// A test of the mail server, from the email settings.
        TestEmail = "test_email",
        /// A report that somebody sent to themselves to try it.
        ReportTest = "report_test",
    }
}
