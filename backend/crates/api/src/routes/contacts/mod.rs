//! People to call.

mod create_contact;
mod delete_contact;
mod list_contacts;
mod update_contact;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_contacts::list_contacts,
            create_contact::create_contact
        ))
        .routes(routes!(
            update_contact::update_contact,
            delete_contact::delete_contact
        ))
}
