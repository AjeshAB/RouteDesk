//! `POST /api/two-factor/backup-codes`

use axum::{Json, extract::State};
use services::two_factor;

use super::{BackupCodesResponse, PasswordAndCodeRequest};
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentSession},
    state::AppState,
};

/// Replaces the backup codes with new ones. The old ones stop working.
#[utoipa::path(
    post,
    path = "/two-factor/backup-codes",
    tag = "two_factor",
    request_body = PasswordAndCodeRequest,
    responses((status = 200, body = BackupCodesResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn replace_backup_codes(
    State(state): State<AppState>,
    CurrentSession(current): CurrentSession,
    ApiJson(body): ApiJson<PasswordAndCodeRequest>,
) -> ApiResult<Json<BackupCodesResponse>> {
    let backup_codes =
        two_factor::replace_backup_codes(&state.ctx, &current, body.password, &body.code).await?;
    Ok(Json(BackupCodesResponse { backup_codes }))
}
