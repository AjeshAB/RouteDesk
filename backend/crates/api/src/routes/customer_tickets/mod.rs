//! Tickets in the customer portal.

mod create_customer_ticket;
mod get_customer_ticket;
mod list_customer_replies;
mod list_customer_ticket_types;
mod list_customer_tickets;
mod reply_to_ticket;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_customer_tickets::list_customer_tickets,
            create_customer_ticket::create_customer_ticket
        ))
        .routes(routes!(
            list_customer_ticket_types::list_customer_ticket_types
        ))
        .routes(routes!(get_customer_ticket::get_customer_ticket))
        .routes(routes!(
            list_customer_replies::list_customer_replies,
            reply_to_ticket::reply_to_ticket
        ))
}
