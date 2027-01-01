//! Reports about income and costs.

mod export_report;
mod get_report;
mod list_report_entries;
mod report_filter_query;
mod report_grouping_query;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_report::get_report))
        .routes(routes!(list_report_entries::list_report_entries))
        .routes(routes!(export_report::export_report))
}
