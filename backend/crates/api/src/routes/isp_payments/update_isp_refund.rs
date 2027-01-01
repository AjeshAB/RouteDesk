//! `PUT /api/isp-refunds/{id}`

use axum::{Json, extract::State};
use domain::isp_payments::{IspRefund, IspRefundInput};
use services::isp_payments;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a refund, such as one that arrived.
#[utoipa::path(
    put,
    path = "/isp-refunds/{id}",
    tag = "isp-payments",
    params(("id" = Uuid, Path)),
    request_body = IspRefundInput,
    responses((status = 200, body = IspRefund), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_isp_refund(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<IspRefundInput>,
) -> ApiResult<Json<IspRefund>> {
    Ok(Json(
        isp_payments::update_isp_refund(&state.ctx, &actor, id, body).await?,
    ))
}
