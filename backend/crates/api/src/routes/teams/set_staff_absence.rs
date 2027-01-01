//! `PUT /api/staff/{id}/absence`

use axum::{Json, extract::State};
use domain::teams::StaffAbsence;
use services::teams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Notes that a member of staff is away or back.
#[utoipa::path(
    put,
    path = "/staff/{id}/absence",
    tag = "teams",
    params(("id" = Uuid, Path)),
    request_body = StaffAbsence,
    responses((status = 200, body = StaffAbsence), (status = "4XX", body = ErrorBody)),
)]
pub async fn set_staff_absence(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<StaffAbsence>,
) -> ApiResult<Json<StaffAbsence>> {
    Ok(Json(
        teams::set_staff_absence(&state.ctx, &actor, id, body).await?,
    ))
}
