//! Managing role sets.

mod create_role_set;
mod delete_role_set;
mod list_role_sets;
mod role_set_request;
mod update_role_set;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_role_sets::list_role_sets,
            create_role_set::create_role_set
        ))
        .routes(routes!(
            update_role_set::update_role_set,
            delete_role_set::delete_role_set
        ))
}
