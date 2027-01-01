//! `GET /api/isp-payments/{id}`

use axum::{Json, extract::State};
use domain::isp_payments::IspPaymentDetails;
use services::isp_payments;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Loads a payment with what it was for and its refunds.
#[utoipa::path(
    get,
    path = "/isp-payments/{id}",
    tag = "isp-payments",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = IspPaymentDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_isp_payment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<IspPaymentDetails>> {
    Ok(Json(
        isp_payments::get_isp_payment(&state.ctx, &actor, id).await?,
    ))
}
