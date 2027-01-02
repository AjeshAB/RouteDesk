//! `GET /api/two-factor`

use axum::{Json, extract::State};
use domain::two_factor::TwoFactorStatus;
use services::two_factor;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentSession,
    state::AppState,
};

/// Says whether two-step sign-in is on for the signed-in person.
#[utoipa::path(
    get,
    path = "/two-factor",
    tag = "two_factor",
    responses((status = 200, body = TwoFactorStatus), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_two_factor_status(
    State(state): State<AppState>,
    CurrentSession(current): CurrentSession,
) -> ApiResult<Json<TwoFactorStatus>> {
    Ok(Json(two_factor::get_status(&state.ctx, &current).await?))
}
