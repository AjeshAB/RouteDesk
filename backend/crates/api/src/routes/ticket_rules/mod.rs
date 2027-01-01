//! Rules that change tickets by themselves.

mod create_ticket_rule;
mod delete_ticket_rule;
mod list_ticket_rules;
mod order_ticket_rules;
mod update_ticket_rule;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_ticket_rules::list_ticket_rules,
            create_ticket_rule::create_ticket_rule
        ))
        .routes(routes!(
            update_ticket_rule::update_ticket_rule,
            delete_ticket_rule::delete_ticket_rule
        ))
        .routes(routes!(order_ticket_rules::order_ticket_rules))
}
