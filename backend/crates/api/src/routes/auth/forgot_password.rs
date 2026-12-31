//! `POST /api/auth/forgot-password`

use axum::{extract::State, http::StatusCode};
use serde::Deserialize;
use services::auth;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::ApiJson,
    state::AppState,
};

/// Whose password was forgotten.
#[derive(Deserialize, ToSchema)]
pub struct ForgotPasswordRequest {
    /// Login name.
    email: String,
}

/// Emails a reset link. Gives the same answer whether or not the account exists.
#[utoipa::path(
    post,
    path = "/auth/forgot-password",
    tag = "auth",
    request_body = ForgotPasswordRequest,
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn forgot_password(
    State(state): State<AppState>,
    ApiJson(body): ApiJson<ForgotPasswordRequest>,
) -> ApiResult<StatusCode> {
    auth::request_password_reset(&state.ctx, &body.email).await?;
    Ok(StatusCode::NO_CONTENT)
}
