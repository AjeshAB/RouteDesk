//! `POST /api/auth/reset-password`

use axum::{extract::State, http::StatusCode};
use serde::Deserialize;
use services::auth;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::ApiJson,
    state::AppState,
};

/// The link and the new password.
#[derive(Deserialize, ToSchema)]
pub struct ResetPasswordRequest {
    /// The secret from the link.
    token: String,
    /// Password to use from now on.
    new_password: String,
}

/// Sets a new password with a reset link, and logs out every device.
#[utoipa::path(
    post,
    path = "/auth/reset-password",
    tag = "auth",
    request_body = ResetPasswordRequest,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn reset_password(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<ResetPasswordRequest>,
) -> ApiResult<StatusCode> {
    auth::reset_password(&state.ctx, &body.token, body.new_password).await?;
    Ok(StatusCode::NO_CONTENT)
}
