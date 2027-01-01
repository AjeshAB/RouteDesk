//! `GET /api/isp-dues`

use axum::{Json, extract::State};
use domain::{
    isp_payments::{IspDue, IspDueFilter, IspDueTotal},
    shared::PageRequest,
};
use serde::{Deserialize, Serialize};
use services::isp_payments;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Limits the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListIspDuesQuery {
    /// Words in the name of the ISP, project, location, link or charge.
    search: Option<String>,
    /// Only this ISP.
    isp_id: Option<Uuid>,
    /// Only this project.
    project_id: Option<Uuid>,
    /// Only this link.
    link_id: Option<Uuid>,
    /// Only this type of charge.
    type_id: Option<Uuid>,
    /// How many days ahead to look, up to 400. -1 lists only what is late. 30 if left
    /// out.
    days: Option<i64>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// One page of what is due, with the sums of all pages.
#[derive(Serialize, ToSchema)]
pub struct IspDuesResponse {
    /// Rows on this page.
    items: Vec<IspDue>,
    /// Rows across all pages.
    total: i64,
    /// This page's number, starting at 1.
    page: u32,
    /// Rows per page.
    page_size: u32,
    /// What they come to, for each currency.
    totals: Vec<IspDueTotal>,
}

/// Lists what ISPs have to be paid, the earliest first.
#[utoipa::path(
    get,
    path = "/isp-dues",
    tag = "isp-payments",
    params(ListIspDuesQuery),
    responses((status = 200, body = IspDuesResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_isp_dues(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListIspDuesQuery>,
) -> ApiResult<Json<IspDuesResponse>> {
    let filter = IspDueFilter {
        search: query.search,
        isp_id: query.isp_id,
        project_id: query.project_id,
        link_id: query.link_id,
        type_id: query.type_id,
    };
    let page = PageRequest::new(query.page, query.page_size);
    let days = query.days.unwrap_or(30);
    let list = isp_payments::list_isp_dues(&state.ctx, &actor, &filter, days, page).await?;
    Ok(Json(IspDuesResponse {
        items: list.page.items,
        total: list.page.total,
        page: list.page.page,
        page_size: list.page.page_size,
        totals: list.totals,
    }))
}
