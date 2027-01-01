//! `GET /api/monitoring/report`

use axum::{Json, extract::State};
use domain::{
    monitoring::{AnalyticsRange, LinkReportRow, ReportSort},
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

/// Chooses the time, the links and their order.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UptimeReportQuery {
    /// How far to look back.
    range: AnalyticsRange,
    /// What comes first.
    sort: ReportSort,
    /// Only links of this project.
    project_id: Option<Uuid>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Compares links over a range of time, the worst first.
#[utoipa::path(
    get,
    path = "/monitoring/report",
    tag = "monitoring",
    params(UptimeReportQuery),
    responses((status = 200, body = Page<LinkReportRow>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_uptime_report(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<UptimeReportQuery>,
) -> ApiResult<Json<Page<LinkReportRow>>> {
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        monitoring::list_uptime_report(
            &state.ctx,
            &actor,
            query.range,
            query.sort,
            query.project_id,
            page,
        )
        .await?,
    ))
}
