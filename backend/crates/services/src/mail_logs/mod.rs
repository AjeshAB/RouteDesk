//! The mail log: every email that RouteDesk sends or reads.
//!
//! The emails that wait in tables of their own (tickets, alerts and reports) are
//! written in the log by the services that write them down and send them. Those
//! that go out at once pass through [`send_logged`].

mod delete_old_mail_logs;
mod get_mail_log;
mod list_mail_logs;
mod send_logged;
mod summarise_mail_logs;

pub use delete_old_mail_logs::delete_old_mail_logs;
pub use get_mail_log::get_mail_log;
pub use list_mail_logs::list_mail_logs;
pub(crate) use send_logged::send_logged;
pub use summarise_mail_logs::summarise_mail_logs;
