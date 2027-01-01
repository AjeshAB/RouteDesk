//! `GET /api/reports/finance/entries`

use axum::{Json, extract::State};
use domain::{
    reports::ReportEntry,
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::reports;
use utoipa::IntoParams;

use super::report_filter_query::ReportFilterQuery;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Which page of the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PageQuery {
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists what is behind the sums of a report, newest first.
#[utoipa::path(
    get,
    path = "/reports/finance/entries",
    tag = "reports",
    params(ReportFilterQuery, PageQuery),
    responses((status = 200, body = Page<ReportEntry>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_report_entries(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(filter): ApiQuery<ReportFilterQuery>,
    ApiQuery(page): ApiQuery<PageQuery>,
) -> ApiResult<Json<Page<ReportEntry>>> {
    let page = PageRequest::new(page.page, page.page_size);
    Ok(Json(
        reports::list_report_entries(&state.ctx, &actor, &filter.into(), page).await?,
    ))
}
