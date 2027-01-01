//! `GET /api/isp-payments`

use axum::{Json, extract::State};
use chrono::NaiveDate;
use domain::{
    isp_payments::{IspPayment, IspPaymentFilter, IspPaymentStatus},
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
pub struct ListIspPaymentsQuery {
    /// Part of a reference, bill number, ISP, project, location or link code.
    search: Option<String>,
    /// Only with this status.
    status: Option<IspPaymentStatus>,
    /// Only to this ISP.
    isp_id: Option<Uuid>,
    /// Only for this project.
    project_id: Option<Uuid>,
    /// Only for this link.
    link_id: Option<Uuid>,
    /// Only for this type of charge.
    type_id: Option<Uuid>,
    /// Only from this day on.
    from: Option<NaiveDate>,
    /// Only until this day.
    to: Option<NaiveDate>,
    /// Only those without the ISP's invoice as a file.
    is_bill_missing: Option<bool>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists payments to ISPs, newest first.
#[utoipa::path(
    get,
    path = "/isp-payments",
    tag = "isp-payments",
    params(ListIspPaymentsQuery),
    responses((status = 200, body = Page<IspPayment>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_isp_payments(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListIspPaymentsQuery>,
) -> ApiResult<Json<Page<IspPayment>>> {
    let filter = IspPaymentFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        status: query.status,
        isp_id: query.isp_id,
        project_id: query.project_id,
        link_id: query.link_id,
        type_id: query.type_id,
        from: query.from,
        to: query.to,
        is_bill_missing: query.is_bill_missing.unwrap_or(false),
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        isp_payments::list_isp_payments(&state.ctx, &actor, &filter, page).await?,
    ))
}
