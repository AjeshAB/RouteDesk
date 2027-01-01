//! `POST /api/isp-payments`

use axum::{Json, extract::State, http::StatusCode};
use domain::isp_payments::{IspPaymentDetails, IspPaymentInput};
use services::isp_payments;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Records a payment to an ISP.
#[utoipa::path(
    post,
    path = "/isp-payments",
    tag = "isp-payments",
    request_body = IspPaymentInput,
    responses((status = 201, body = IspPaymentDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_isp_payment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<IspPaymentInput>,
) -> ApiResult<(StatusCode, Json<IspPaymentDetails>)> {
    let created = isp_payments::create_isp_payment(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
