//! `GET /api/monitoring/groups`

use axum::{Json, extract::State};
use domain::{
    monitoring::{AnalyticsRange, GroupBy, GroupSort, LinkGroup, MonitoringStatus},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::monitoring::{self, Grouping};
use utoipa::IntoParams;

use super::link_filter_query::LinkFilterQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Chooses the groups, the time and the order.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct LinkGroupsQuery {
    /// What links are grouped by.
    by: GroupBy,
    /// How far the figures look back.
    range: AnalyticsRange,
    /// What comes first.
    sort: GroupSort,
    /// Only groups that have a link with this status.
    status: Option<MonitoringStatus>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Adds up links by project, location or ISP.
#[utoipa::path(
    get,
    path = "/monitoring/groups",
    tag = "monitoring",
    params(LinkFilterQuery, LinkGroupsQuery),
    responses((status = 200, body = Page<LinkGroup>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_link_groups(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(filter): ApiQuery<LinkFilterQuery>,
    ApiQuery(query): ApiQuery<LinkGroupsQuery>,
) -> ApiResult<Json<Page<LinkGroup>>> {
    let grouping = Grouping {
        by: query.by,
        range: query.range,
        status: query.status,
        sort: query.sort,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        monitoring::list_link_groups(&state.ctx, &actor, grouping, filter.into(), page).await?,
    ))
}
