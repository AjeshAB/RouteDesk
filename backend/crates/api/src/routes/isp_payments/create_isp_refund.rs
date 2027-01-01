//! `POST /api/isp-payments/{id}/refunds`

use axum::{Json, extract::State, http::StatusCode};
use domain::isp_payments::{IspRefund, IspRefundInput};
use serde::Deserialize;
use services::isp_payments;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// The line and what is asked back for it.
#[derive(Deserialize, ToSchema)]
pub struct CreateIspRefundRequest {
    /// Line of the payment.
    line_id: Uuid,
    /// The refund.
    refund: IspRefundInput,
}

/// Adds a refund for one line of a payment.
#[utoipa::path(
    post,
    path = "/isp-payments/{id}/refunds",
    tag = "isp-payments",
    params(("id" = Uuid, Path)),
    request_body = CreateIspRefundRequest,
    responses((status = 201, body = IspRefund), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_isp_refund(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<CreateIspRefundRequest>,
) -> ApiResult<(StatusCode, Json<IspRefund>)> {
    let created =
        isp_payments::create_isp_refund(&state.ctx, &actor, id, body.line_id, body.refund).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
