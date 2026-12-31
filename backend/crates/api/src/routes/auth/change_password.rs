//! `POST /api/auth/change-password`

use axum::{extract::State, http::StatusCode};
use serde::Deserialize;
use services::auth;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentSession},
    state::AppState,
};

/// The old and the new password.
#[derive(Deserialize, ToSchema)]
pub struct ChangePasswordRequest {
    /// Password in use now.
    current_password: String,
    /// Password to use from now on.
    new_password: String,
}

/// Changes the signed-in person's password and logs out their other devices.
#[utoipa::path(
    post,
    path = "/auth/change-password",
    tag = "auth",
    request_body = ChangePasswordRequest,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn change_password(
    State(state): State<AppState>,
    CurrentSession(current): CurrentSession,
    ApiJson(body): ApiJson<ChangePasswordRequest>,
) -> ApiResult<StatusCode> {
    auth::change_password(
        &state.ctx,
        &current,
        body.current_password,
        body.new_password,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}
