//! Reference data that every form needs.

mod list_countries;
mod list_fields;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_countries::list_countries))
        .routes(routes!(list_fields::list_fields))
}
