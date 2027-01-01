//! `GET /api/work-calendars`

use axum::{Json, extract::State};
use domain::work_calendars::WorkCalendar;
use services::work_calendars;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists every calendar.
#[utoipa::path(
    get,
    path = "/work-calendars",
    tag = "work_calendars",
    responses((status = 200, body = [WorkCalendar]), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_work_calendars(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<WorkCalendar>>> {
    Ok(Json(
        work_calendars::list_work_calendars(&state.ctx, &actor).await?,
    ))
}
