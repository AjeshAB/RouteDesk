//! ISP links and their stages.

mod create_link;
mod delete_link;
mod get_link;
mod list_link_stages;
mod list_links;
mod move_link;
mod update_link;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_links::list_links, create_link::create_link))
        .routes(routes!(
            get_link::get_link,
            update_link::update_link,
            delete_link::delete_link
        ))
        .routes(routes!(
            list_link_stages::list_link_stages,
            move_link::move_link
        ))
}
