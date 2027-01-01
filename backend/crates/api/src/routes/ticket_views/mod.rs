//! Saved views of tickets.

mod create_ticket_view;
mod delete_ticket_view;
mod list_ticket_views;
mod pin_ticket_view;
mod update_ticket_view;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_ticket_views::list_ticket_views,
            create_ticket_view::create_ticket_view
        ))
        .routes(routes!(
            update_ticket_view::update_ticket_view,
            delete_ticket_view::delete_ticket_view
        ))
        .routes(routes!(pin_ticket_view::pin_ticket_view))
}
