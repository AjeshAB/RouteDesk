//! Locations: the sites of a project.

mod create_location;
mod delete_location;
mod get_location;
mod list_locations;
mod update_location;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_locations::list_locations,
            create_location::create_location
        ))
        .routes(routes!(
            get_location::get_location,
            update_location::update_location,
            delete_location::delete_location
        ))
}
