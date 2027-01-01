//! Live monitoring of links and figures about their past.

mod get_link_analytics;
mod get_link_monitoring;
mod get_monitor_filters;
mod get_monitor_summary;
pub(super) mod link_filter_query;
mod list_link_checks;
mod list_link_groups;
mod list_monitored_links;
mod list_uptime_report;
mod ping_link;
mod set_link_monitor;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_monitored_links::list_monitored_links))
        .routes(routes!(get_monitor_summary::get_monitor_summary))
        .routes(routes!(get_monitor_filters::get_monitor_filters))
        .routes(routes!(list_link_groups::list_link_groups))
        .routes(routes!(list_uptime_report::list_uptime_report))
        .routes(routes!(
            get_link_monitoring::get_link_monitoring,
            set_link_monitor::set_link_monitor
        ))
        .routes(routes!(get_link_analytics::get_link_analytics))
        .routes(routes!(list_link_checks::list_link_checks))
        .routes(routes!(ping_link::ping_link))
}
