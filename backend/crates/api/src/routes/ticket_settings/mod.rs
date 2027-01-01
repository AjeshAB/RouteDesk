//! The lists and settings that shape tickets.

mod create_ticket_entry_type;
mod create_ticket_priority;
mod create_ticket_status;
mod create_ticket_type;
mod get_ticket_options;
mod update_ticket_entry_type;
mod update_ticket_priority;
mod update_ticket_settings;
mod update_ticket_status;
mod update_ticket_type;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_ticket_entry_type::create_ticket_entry_type))
        .routes(routes!(create_ticket_priority::create_ticket_priority))
        .routes(routes!(create_ticket_status::create_ticket_status))
        .routes(routes!(create_ticket_type::create_ticket_type))
        .routes(routes!(get_ticket_options::get_ticket_options))
        .routes(routes!(update_ticket_entry_type::update_ticket_entry_type))
        .routes(routes!(update_ticket_priority::update_ticket_priority))
        .routes(routes!(update_ticket_settings::update_ticket_settings))
        .routes(routes!(update_ticket_status::update_ticket_status))
        .routes(routes!(update_ticket_type::update_ticket_type))
}
