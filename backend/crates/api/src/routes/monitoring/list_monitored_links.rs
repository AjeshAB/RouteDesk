//! `GET /api/monitoring/links`

use axum::{Json, extract::State};
use domain::{
    monitoring::{LiveSort, MonitoredLink, MonitoringStatus},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::monitoring;
use utoipa::IntoParams;

use super::link_filter_query::LinkFilterQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Chooses the status, the order and the page.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListMonitoredLinksQuery {
    /// Only links with this status.
    status: Option<MonitoringStatus>,
    /// What comes first. Problems if left out.
    sort: Option<LiveSort>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists links with their live status.
#[utoipa::path(
    get,
    path = "/monitoring/links",
    tag = "monitoring",
    params(LinkFilterQuery, ListMonitoredLinksQuery),
    responses((status = 200, body = Page<MonitoredLink>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_monitored_links(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(filter): ApiQuery<LinkFilterQuery>,
    ApiQuery(query): ApiQuery<ListMonitoredLinksQuery>,
) -> ApiResult<Json<Page<MonitoredLink>>> {
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        monitoring::list_monitored_links(
            &state.ctx,
            &actor,
            filter.into(),
            query.status,
            query.sort.unwrap_or(LiveSort::Problems),
            page,
        )
        .await?,
    ))
}
