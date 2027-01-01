//! `DELETE /api/isp-refunds/{id}`

use axum::{extract::State, http::StatusCode};
use services::isp_payments;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a refund that was entered by mistake.
#[utoipa::path(
    delete,
    path = "/isp-refunds/{id}",
    tag = "isp-payments",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_isp_refund(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    isp_payments::delete_isp_refund(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
