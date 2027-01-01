//! `GET /api/teams`

use axum::{Json, extract::State};
use domain::teams::Team;
use services::teams;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists every team, those in use first.
#[utoipa::path(
    get,
    path = "/teams",
    tag = "teams",
    responses((status = 200, body = Vec<Team>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_teams(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<Team>>> {
    Ok(Json(teams::list_teams(&state.ctx, &actor).await?))
}
