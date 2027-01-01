//! Tickets and their timelines.

mod add_ticket_entry;
mod assign_ticket;
mod change_ticket_status;
mod correct_ticket_entry;
mod create_ticket;
mod delete_ticket;
mod get_ticket;
mod list_ticket_candidates;
mod list_ticket_timeline;
mod list_tickets;
mod update_ticket;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_tickets::list_tickets,
            create_ticket::create_ticket
        ))
        .routes(routes!(
            get_ticket::get_ticket,
            update_ticket::update_ticket,
            delete_ticket::delete_ticket
        ))
        .routes(routes!(change_ticket_status::change_ticket_status))
        .routes(routes!(assign_ticket::assign_ticket))
        .routes(routes!(list_ticket_candidates::list_ticket_candidates))
        .routes(routes!(list_ticket_timeline::list_ticket_timeline))
        .routes(routes!(add_ticket_entry::add_ticket_entry))
        .routes(routes!(correct_ticket_entry::correct_ticket_entry))
}
