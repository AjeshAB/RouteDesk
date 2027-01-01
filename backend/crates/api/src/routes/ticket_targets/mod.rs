//! Time targets for tickets.

mod create_ticket_target;
mod delete_ticket_target;
mod list_ticket_targets;
mod update_ticket_target;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_ticket_targets::list_ticket_targets,
            create_ticket_target::create_ticket_target
        ))
        .routes(routes!(
            update_ticket_target::update_ticket_target,
            delete_ticket_target::delete_ticket_target
        ))
}
