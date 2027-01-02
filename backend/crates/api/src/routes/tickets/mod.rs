//! Tickets and their timelines.

mod add_ticket_entry;
mod assign_ticket;
mod boost_ticket;
mod change_ticket_status;
mod change_tickets;
mod correct_ticket_entry;
mod create_ticket;
mod delete_ticket;
mod export_tickets;
mod follow_ticket;
mod get_ticket;
mod group_tickets;
mod list_ticket_candidates;
mod list_ticket_fields;
mod list_ticket_people;
mod list_ticket_tags;
mod list_ticket_timeline;
mod merge_ticket;
mod search_tickets;
mod set_ticket_tags;
mod unfollow_ticket;
mod update_ticket;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create_ticket::create_ticket))
        .routes(routes!(search_tickets::search_tickets))
        .routes(routes!(group_tickets::group_tickets))
        .routes(routes!(export_tickets::export_tickets))
        .routes(routes!(change_tickets::change_tickets))
        .routes(routes!(list_ticket_fields::list_ticket_fields))
        .routes(routes!(list_ticket_tags::list_ticket_tags))
        .routes(routes!(list_ticket_people::list_ticket_people))
        .routes(routes!(set_ticket_tags::set_ticket_tags))
        .routes(routes!(merge_ticket::merge_ticket))
        .routes(routes!(
            get_ticket::get_ticket,
            update_ticket::update_ticket,
            delete_ticket::delete_ticket
        ))
        .routes(routes!(change_ticket_status::change_ticket_status))
        .routes(routes!(boost_ticket::boost_ticket))
        .routes(routes!(
            follow_ticket::follow_ticket,
            unfollow_ticket::unfollow_ticket
        ))
        .routes(routes!(assign_ticket::assign_ticket))
        .routes(routes!(list_ticket_candidates::list_ticket_candidates))
        .routes(routes!(list_ticket_timeline::list_ticket_timeline))
        .routes(routes!(add_ticket_entry::add_ticket_entry))
        .routes(routes!(correct_ticket_entry::correct_ticket_entry))
}
