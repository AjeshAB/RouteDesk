//! Emails between customers and the helpdesk.

mod get_mail_status;
mod get_ticket_email_settings;
mod list_email_contacts;
mod list_received_emails;
mod send_test_email;
mod set_email_addresses;
mod update_ticket_email_settings;

pub(super) use send_test_email::TestEmailSent;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            get_ticket_email_settings::get_ticket_email_settings,
            update_ticket_email_settings::update_ticket_email_settings
        ))
        .routes(routes!(get_mail_status::get_mail_status))
        .routes(routes!(send_test_email::send_test_email))
        .routes(routes!(list_received_emails::list_received_emails))
        .routes(routes!(list_email_contacts::list_email_contacts))
        .routes(routes!(set_email_addresses::set_email_addresses))
}
