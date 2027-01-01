//! `PUT /api/work-calendars/{id}`

use axum::{Json, extract::State};
use domain::work_calendars::{WorkCalendar, WorkCalendarInput};
use services::work_calendars;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a calendar.
#[utoipa::path(
    put,
    path = "/work-calendars/{id}",
    tag = "work_calendars",
    params(("id" = Uuid, Path)),
    request_body = WorkCalendarInput,
    responses((status = 200, body = WorkCalendar), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_work_calendar(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<WorkCalendarInput>,
) -> ApiResult<Json<WorkCalendar>> {
    Ok(Json(
        work_calendars::update_work_calendar(&state.ctx, &actor, id, body).await?,
    ))
}
