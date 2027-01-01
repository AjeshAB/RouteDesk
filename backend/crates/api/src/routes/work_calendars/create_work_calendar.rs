//! `POST /api/work-calendars`

use axum::{Json, extract::State, http::StatusCode};
use domain::work_calendars::{WorkCalendar, WorkCalendarInput};
use services::work_calendars;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a calendar.
#[utoipa::path(
    post,
    path = "/work-calendars",
    tag = "work_calendars",
    request_body = WorkCalendarInput,
    responses((status = 201, body = WorkCalendar), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_work_calendar(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<WorkCalendarInput>,
) -> ApiResult<(StatusCode, Json<WorkCalendar>)> {
    let created = work_calendars::create_work_calendar(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
