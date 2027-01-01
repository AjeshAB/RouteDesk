//! `POST /api/alerts/read`

use axum::{extract::State, http::StatusCode};
use services::alerts;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Marks all of your alerts as seen.
#[utoipa::path(
    post,
    path = "/alerts/read",
    tag = "alerts",
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn read_alerts(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<StatusCode> {
    alerts::read_alerts(&state.ctx, &actor).await?;
    Ok(StatusCode::NO_CONTENT)
}
