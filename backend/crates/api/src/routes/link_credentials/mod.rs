//! Logins of a link and their passwords.

mod create_credential;
mod delete_credential;
mod list_credentials;
mod reveal_password;
mod update_credential;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_credentials::list_credentials,
            create_credential::create_credential
        ))
        .routes(routes!(
            update_credential::update_credential,
            delete_credential::delete_credential
        ))
        .routes(routes!(reveal_password::reveal_password))
}
