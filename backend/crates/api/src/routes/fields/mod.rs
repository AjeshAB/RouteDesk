//! The optional details of records, and how an administrator changes them.

mod create_custom_field;
mod list_fields;
mod set_field_rule;
mod update_custom_field;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_fields::list_fields))
        .routes(routes!(set_field_rule::set_field_rule))
        .routes(routes!(create_custom_field::create_custom_field))
        .routes(routes!(update_custom_field::update_custom_field))
}
