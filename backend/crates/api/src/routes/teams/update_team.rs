//! `PUT /api/teams/{id}`

use axum::{Json, extract::State};
use domain::teams::{Team, TeamInput};
use services::teams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a team. Its people get the access of a newly chosen role at once.
#[utoipa::path(
    put,
    path = "/teams/{id}",
    tag = "teams",
    params(("id" = Uuid, Path)),
    request_body = TeamInput,
    responses((status = 200, body = Team), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_team(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TeamInput>,
) -> ApiResult<Json<Team>> {
    Ok(Json(
        teams::update_team(&state.ctx, &actor, id, body).await?,
    ))
}
