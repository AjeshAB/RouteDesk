//! Managing roles.

mod create_role;
mod delete_role;
mod get_role;
mod list_roles;
mod require_two_factor;
mod role_response;
mod update_role;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_roles::list_roles, create_role::create_role))
        .routes(routes!(
            get_role::get_role,
            update_role::update_role,
            delete_role::delete_role
        ))
        .routes(routes!(require_two_factor::require_two_factor))
}
