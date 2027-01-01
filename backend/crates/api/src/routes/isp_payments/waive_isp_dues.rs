//! `POST /api/isp-dues/waive`

use axum::{extract::State, http::StatusCode};
use domain::isp_payments::IspWaiverInput;
use services::isp_payments;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Notes that there is nothing to pay for some periods. They leave the list of
/// what is due.
#[utoipa::path(
    post,
    path = "/isp-dues/waive",
    tag = "isp-payments",
    request_body = IspWaiverInput,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn waive_isp_dues(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<IspWaiverInput>,
) -> ApiResult<StatusCode> {
    isp_payments::waive_isp_dues(&state.ctx, &actor, body).await?;
    Ok(StatusCode::NO_CONTENT)
}
