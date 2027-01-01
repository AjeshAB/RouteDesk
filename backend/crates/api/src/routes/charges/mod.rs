//! What customers pay, and what ISPs cost.

mod create_charge;
mod delete_charge;
mod list_charges;
mod update_charge;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_charges::list_charges,
            create_charge::create_charge
        ))
        .routes(routes!(
            update_charge::update_charge,
            delete_charge::delete_charge
        ))
}
