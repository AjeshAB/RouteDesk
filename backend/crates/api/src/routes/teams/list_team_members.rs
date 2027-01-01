//! `GET /api/teams/{id}/members`

use axum::{Json, extract::State};
use domain::teams::TeamMember;
use services::teams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Lists the people in a team, leads first.
#[utoipa::path(
    get,
    path = "/teams/{id}/members",
    tag = "teams",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<TeamMember>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_team_members(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Vec<TeamMember>>> {
    Ok(Json(
        teams::list_team_members(&state.ctx, &actor, id).await?,
    ))
}
