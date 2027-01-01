//! `GET /api/reports/finance`

use axum::{Json, extract::State};
use domain::reports::{ReportGroup, ReportSums};
use serde::Serialize;
use services::reports;
use utoipa::ToSchema;

use super::{report_filter_query::ReportFilterQuery, report_grouping_query::ReportGroupingQuery};
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// The sums of a report.
#[derive(Serialize, ToSchema)]
pub struct ReportResponse {
    /// Everything, for each currency.
    totals: Vec<ReportSums>,
    /// The same split into groups.
    groups: Vec<ReportGroup>,
}

/// Adds up income and costs before tax.
#[utoipa::path(
    get,
    path = "/reports/finance",
    tag = "reports",
    params(ReportFilterQuery, ReportGroupingQuery),
    responses((status = 200, body = ReportResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_report(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(filter): ApiQuery<ReportFilterQuery>,
    ApiQuery(grouping): ApiQuery<ReportGroupingQuery>,
) -> ApiResult<Json<ReportResponse>> {
    let report = reports::get_report(&state.ctx, &actor, &filter.into(), grouping.group_by).await?;
    Ok(Json(ReportResponse {
        totals: report.totals,
        groups: report.groups,
    }))
}
