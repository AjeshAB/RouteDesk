//! `GET /api/teams/{id}`

use axum::{Json, extract::State};
use domain::teams::Team;
use services::teams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Returns one team.
#[utoipa::path(
    get,
    path = "/teams/{id}",
    tag = "teams",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Team), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_team(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Team>> {
    Ok(Json(teams::get_team(&state.ctx, &actor, id).await?))
}
