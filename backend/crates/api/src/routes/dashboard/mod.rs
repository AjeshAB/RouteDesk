//! The first page of the customer portal.

mod get_dashboard;
mod get_performance;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_dashboard::get_dashboard))
        .routes(routes!(get_performance::get_performance))
}
