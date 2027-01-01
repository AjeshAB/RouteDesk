//! Emails between customers and the helpdesk: what is sent when, and how an email
//! that comes in becomes a ticket or a reply.

mod addresses;
mod answer_text;
mod contact;
mod event;
mod footer;
mod outcome;
mod records;
mod settings;
mod ticket_codes;

pub use addresses::{add_address, checked_addresses};
pub use answer_text::{answer_text, whole_text};
pub use contact::EmailContact;
pub use event::TicketEmailEvent;
pub use footer::{EmailFooter, email_subject};
pub use outcome::IncomingOutcome;
pub use records::{MailStatus, ReceivedEmail};
pub use settings::{TicketEmailMessage, TicketEmailSettings, TicketEmailSettingsInput};
pub use ticket_codes::ticket_codes;
