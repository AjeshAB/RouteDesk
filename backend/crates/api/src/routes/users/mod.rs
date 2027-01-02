//! Managing users.

mod create_user;
mod get_user;
mod list_users;
mod reset_user_password;
mod reset_user_two_factor;
mod update_user;
mod user_request;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_users::list_users, create_user::create_user))
        .routes(routes!(get_user::get_user, update_user::update_user))
        .routes(routes!(reset_user_password::reset_user_password))
        .routes(routes!(reset_user_two_factor::reset_user_two_factor))
}
