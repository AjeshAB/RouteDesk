//! `POST /api/isp-payments/{id}/reject`

use axum::{Json, extract::State};
use domain::isp_payments::{IspPaymentDetails, IspRejectionInput};
use services::isp_payments;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Notes that a payment does not count, so that what it was for is due again.
#[utoipa::path(
    post,
    path = "/isp-payments/{id}/reject",
    tag = "isp-payments",
    params(("id" = Uuid, Path)),
    request_body = IspRejectionInput,
    responses((status = 200, body = IspPaymentDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn reject_isp_payment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<IspRejectionInput>,
) -> ApiResult<Json<IspPaymentDetails>> {
    Ok(Json(
        isp_payments::reject_isp_payment(&state.ctx, &actor, id, body).await?,
    ))
}
