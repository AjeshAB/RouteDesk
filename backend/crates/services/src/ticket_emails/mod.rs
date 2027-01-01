//! Emails between customers and the helpdesk.
//!
//! Emails to customers are written down in the transaction that causes them
//! ([`email_customer`]) and sent afterwards, so none is lost or sent for something
//! that did not happen. Emails that come in go through [`handle_email`].

pub(crate) mod email_customer;
mod get_mail_status;
mod get_ticket_email_settings;
mod handle_email;
mod keep_attachments;
mod list_email_contacts;
mod list_received_emails;
mod raise_from_email;
mod receive_emails;
mod send_test_email;
mod send_ticket_emails;
mod sender;
mod set_email_addresses;
mod update_ticket_email_settings;

pub use get_mail_status::get_mail_status;
pub use get_ticket_email_settings::get_ticket_email_settings;
pub use list_email_contacts::list_email_contacts;
pub use list_received_emails::list_received_emails;
pub use receive_emails::receive_emails;
pub use send_test_email::send_test_email;
pub use send_ticket_emails::send_ticket_emails;
pub use set_email_addresses::set_email_addresses;
pub use update_ticket_email_settings::update_ticket_email_settings;
