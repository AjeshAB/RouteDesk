//! `POST /api/alerts/{id}/take`

use axum::{extract::State, http::StatusCode};
use services::alerts;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Says that you take care of an alert, which stops its reminders.
#[utoipa::path(
    post,
    path = "/alerts/{id}/take",
    tag = "alerts",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn take_alert(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    alerts::take_alert(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
