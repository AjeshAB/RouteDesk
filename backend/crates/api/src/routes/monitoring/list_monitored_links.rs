//! `GET /api/monitoring/links`

use axum::{Json, extract::State};
use domain::{
    monitoring::{MonitorFilter, MonitoredLink, MonitoringStatus},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::monitoring;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Limits the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListMonitoredLinksQuery {
    /// Part of a code, circuit, IP address, location, project or ISP.
    search: Option<String>,
    /// Only links with this status.
    status: Option<MonitoringStatus>,
    /// Only links of this project.
    project_id: Option<Uuid>,
    /// Only links at this location.
    location_id: Option<Uuid>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists links with their live status, those with problems first.
#[utoipa::path(
    get,
    path = "/monitoring/links",
    tag = "monitoring",
    params(ListMonitoredLinksQuery),
    responses((status = 200, body = Page<MonitoredLink>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_monitored_links(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListMonitoredLinksQuery>,
) -> ApiResult<Json<Page<MonitoredLink>>> {
    let filter = MonitorFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        status: query.status,
        project_id: query.project_id,
        location_id: query.location_id,
        // The service fills this in for customers.
        visible_to: None,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        monitoring::list_monitored_links(&state.ctx, &actor, filter, page).await?,
    ))
}
