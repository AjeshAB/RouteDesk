//! `POST /api/two-factor/turn-off`

use axum::{extract::State, http::StatusCode};
use services::two_factor;

use super::PasswordAndCodeRequest;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentSession},
    state::AppState,
};

/// Turns two-step sign-in off. Refused while a role of the person needs it.
#[utoipa::path(
    post,
    path = "/two-factor/turn-off",
    tag = "two_factor",
    request_body = PasswordAndCodeRequest,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn turn_off_two_factor(
    State(state): State<AppState>,
    CurrentSession(current): CurrentSession,
    ApiJson(body): ApiJson<PasswordAndCodeRequest>,
) -> ApiResult<StatusCode> {
    two_factor::turn_off(&state.ctx, &current, body.password, &body.code).await?;
    Ok(StatusCode::NO_CONTENT)
}
