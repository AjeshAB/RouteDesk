//! `GET /api/staff/{id}/absence`

use axum::{Json, extract::State};
use domain::teams::StaffAbsence;
use services::teams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Tells whether a member of staff is away.
#[utoipa::path(
    get,
    path = "/staff/{id}/absence",
    tag = "teams",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = StaffAbsence), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_staff_absence(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<StaffAbsence>> {
    Ok(Json(
        teams::get_staff_absence(&state.ctx, &actor, id).await?,
    ))
}
