//! `DELETE /api/alert-pauses/{id}`

use axum::{extract::State, http::StatusCode};
use services::alerts;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Ends a pause now.
#[utoipa::path(
    delete,
    path = "/alert-pauses/{id}",
    tag = "alerts",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn end_alert_pause(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    alerts::end_alert_pause(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
