//! `PUT /api/teams/{id}/members/{user_id}`

use axum::{Json, extract::State};
use domain::teams::{TeamMember, TeamPosition};
use serde::Deserialize;
use services::teams;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// What the person is in the team.
#[derive(Deserialize, ToSchema)]
pub struct TeamMemberRequest {
    /// Lead or employee.
    position: TeamPosition,
}

/// Puts a person in a team, or changes what they are there. Returns everyone in
/// the team.
#[utoipa::path(
    put,
    path = "/teams/{id}/members/{user_id}",
    tag = "teams",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    request_body = TeamMemberRequest,
    responses((status = 200, body = Vec<TeamMember>), (status = "4XX", body = ErrorBody)),
)]
pub async fn set_team_member(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath((id, user_id)): ApiPath<(Uuid, Uuid)>,
    ApiJson(body): ApiJson<TeamMemberRequest>,
) -> ApiResult<Json<Vec<TeamMember>>> {
    Ok(Json(
        teams::set_team_member(&state.ctx, &actor, id, user_id, body.position).await?,
    ))
}
