//! `GET /api/isp-refunds`

use axum::{Json, extract::State};
use domain::{
    isp_payments::{IspRefund, IspRefundFilter, IspRefundStatus},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::isp_payments;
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
pub struct ListIspRefundsQuery {
    /// Part of a reason, reference, ISP, project, location or link code.
    search: Option<String>,
    /// Only with this status.
    status: Option<IspRefundStatus>,
    /// Only from this ISP.
    isp_id: Option<Uuid>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists refunds from ISPs, newest request first.
#[utoipa::path(
    get,
    path = "/isp-refunds",
    tag = "isp-payments",
    params(ListIspRefundsQuery),
    responses((status = 200, body = Page<IspRefund>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_isp_refunds(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListIspRefundsQuery>,
) -> ApiResult<Json<Page<IspRefund>>> {
    let filter = IspRefundFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        status: query.status,
        isp_id: query.isp_id,
        payment_id: None,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        isp_payments::list_isp_refunds(&state.ctx, &actor, &filter, page).await?,
    ))
}
