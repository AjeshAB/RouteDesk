//! `PUT /api/isp-payments/{id}`

use axum::{Json, extract::State};
use domain::isp_payments::{IspPaymentDetails, IspPaymentInput};
use services::isp_payments;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Corrects a payment. The ISP and the charges stay.
#[utoipa::path(
    put,
    path = "/isp-payments/{id}",
    tag = "isp-payments",
    params(("id" = Uuid, Path)),
    request_body = IspPaymentInput,
    responses((status = 200, body = IspPaymentDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_isp_payment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<IspPaymentInput>,
) -> ApiResult<Json<IspPaymentDetails>> {
    Ok(Json(
        isp_payments::update_isp_payment(&state.ctx, &actor, id, body).await?,
    ))
}
