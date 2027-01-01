//! `GET /api/monitoring/summary`

use axum::{Json, extract::State};
use domain::monitoring::MonitorSummary;
use services::monitoring;

use super::link_filter_query::LinkFilterQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Counts links by status.
#[utoipa::path(
    get,
    path = "/monitoring/summary",
    tag = "monitoring",
    params(LinkFilterQuery),
    responses((status = 200, body = MonitorSummary), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_monitor_summary(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(filter): ApiQuery<LinkFilterQuery>,
) -> ApiResult<Json<MonitorSummary>> {
    Ok(Json(
        monitoring::get_monitor_summary(&state.ctx, &actor, filter.into()).await?,
    ))
}
