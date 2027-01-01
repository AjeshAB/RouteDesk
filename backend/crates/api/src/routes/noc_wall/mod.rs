//! The NOC wall and its saved filters.

mod create_wall_filter;
mod delete_wall_filter;
mod get_noc_wall;
mod get_wall_filter_choices;
mod list_wall_filters;
mod update_wall_filter;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_noc_wall::get_noc_wall))
        .routes(routes!(get_wall_filter_choices::get_wall_filter_choices))
        .routes(routes!(
            list_wall_filters::list_wall_filters,
            create_wall_filter::create_wall_filter
        ))
        .routes(routes!(
            update_wall_filter::update_wall_filter,
            delete_wall_filter::delete_wall_filter
        ))
}
