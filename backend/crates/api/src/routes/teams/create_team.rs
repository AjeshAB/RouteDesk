//! `POST /api/teams`

use axum::{Json, extract::State, http::StatusCode};
use domain::teams::{Team, TeamInput};
use services::teams;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a team without people.
#[utoipa::path(
    post,
    path = "/teams",
    tag = "teams",
    request_body = TeamInput,
    responses((status = 201, body = Team), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_team(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TeamInput>,
) -> ApiResult<(StatusCode, Json<Team>)> {
    let team = teams::create_team(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(team)))
}
