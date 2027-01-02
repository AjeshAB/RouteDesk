//! `POST /api/two-factor/confirm`

use axum::{Json, extract::State};
use serde::Deserialize;
use services::two_factor;
use utoipa::ToSchema;

use super::BackupCodesResponse;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentSession},
    state::AppState,
};

/// The first code from the app.
#[derive(Deserialize, ToSchema)]
pub struct ConfirmTwoFactorRequest {
    /// The six digits that the app shows.
    code: String,
}

/// Turns two-step sign-in on with a first code from the app, logs out the
/// person's other devices and returns the backup codes.
#[utoipa::path(
    post,
    path = "/two-factor/confirm",
    tag = "two_factor",
    request_body = ConfirmTwoFactorRequest,
    responses((status = 200, body = BackupCodesResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn confirm_two_factor_setup(
    State(state): State<AppState>,
    CurrentSession(current): CurrentSession,
    ApiJson(body): ApiJson<ConfirmTwoFactorRequest>,
) -> ApiResult<Json<BackupCodesResponse>> {
    let backup_codes = two_factor::confirm_setup(&state.ctx, &current, &body.code).await?;
    Ok(Json(BackupCodesResponse { backup_codes }))
}
