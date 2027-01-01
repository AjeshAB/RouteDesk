//! `DELETE /api/work-calendars/{id}`

use axum::{extract::State, http::StatusCode};
use services::work_calendars;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a calendar.
#[utoipa::path(
    delete,
    path = "/work-calendars/{id}",
    tag = "work_calendars",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_work_calendar(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    work_calendars::delete_work_calendar(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
