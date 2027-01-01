//! Internet providers.

mod create_isp;
mod delete_isp;
mod get_isp;
mod list_isps;
mod update_isp;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_isps::list_isps, create_isp::create_isp))
        .routes(routes!(
            get_isp::get_isp,
            update_isp::update_isp,
            delete_isp::delete_isp
        ))
}
