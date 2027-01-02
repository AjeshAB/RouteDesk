//! `POST /api/two-factor/setup`

use axum::{Json, extract::State};
use domain::two_factor::TwoFactorSetup;
use services::two_factor;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentSession,
    state::AppState,
};

/// Creates a new secret for an authenticator app, with its QR code.
///
/// The secret is returned this once, to its owner only. Sign-in does not change
/// until `/two-factor/confirm` receives a first code.
#[utoipa::path(
    post,
    path = "/two-factor/setup",
    tag = "two_factor",
    responses((status = 200, body = TwoFactorSetup), (status = "4XX", body = ErrorBody)),
)]
pub async fn start_two_factor_setup(
    State(state): State<AppState>,
    CurrentSession(current): CurrentSession,
) -> ApiResult<Json<TwoFactorSetup>> {
    Ok(Json(two_factor::start_setup(&state.ctx, &current).await?))
}
