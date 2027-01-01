//! Lists of choices that an administrator can extend.

mod create_list_option;
mod list_options;
mod update_list_option;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            list_options::list_options,
            create_list_option::create_list_option
        ))
        .routes(routes!(update_list_option::update_list_option))
}
