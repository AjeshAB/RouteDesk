//! Logging in and out, and passwords.

mod change_password;
mod current_user;
mod forgot_password;
mod login;
mod login_code;
mod logout;
mod reset_password;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(login::login))
        .routes(routes!(login_code::login_code))
        .routes(routes!(logout::logout))
        .routes(routes!(current_user::current_user))
        .routes(routes!(change_password::change_password))
        .routes(routes!(forgot_password::forgot_password))
        .routes(routes!(reset_password::reset_password))
}
