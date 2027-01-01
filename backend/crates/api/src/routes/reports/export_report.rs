//! `GET /api/reports/finance/export`

use axum::{
    extract::State,
    response::{IntoResponse, Response},
};
use services::reports;

use super::{report_filter_query::ReportFilterQuery, report_grouping_query::ReportGroupingQuery};
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    file_headers::file_headers,
    routes::XLSX,
    state::AppState,
};

/// Downloads a report as a spreadsheet, with its sums and every entry.
#[utoipa::path(
    get,
    path = "/reports/finance/export",
    tag = "reports",
    params(ReportFilterQuery, ReportGroupingQuery),
    responses(
        (
            status = 200,
            content_type = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            body = Vec<u8>,
        ),
        (status = "4XX", body = ErrorBody),
    ),
)]
pub async fn export_report(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(filter): ApiQuery<ReportFilterQuery>,
    ApiQuery(grouping): ApiQuery<ReportGroupingQuery>,
) -> ApiResult<Response> {
    let file =
        reports::export_report(&state.ctx, &actor, &filter.into(), grouping.group_by).await?;
    let headers = file_headers("RouteDesk finance report.xlsx", XLSX, false);
    Ok((headers, file).into_response())
}
