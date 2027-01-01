//! `DELETE /api/teams/{id}/members/{user_id}`

use axum::{extract::State, http::StatusCode};
use services::teams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Takes a person out of a team, together with the role that came with it.
#[utoipa::path(
    delete,
    path = "/teams/{id}/members/{user_id}",
    tag = "teams",
    params(("id" = Uuid, Path), ("user_id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn remove_team_member(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath((id, user_id)): ApiPath<(Uuid, Uuid)>,
) -> ApiResult<StatusCode> {
    teams::remove_team_member(&state.ctx, &actor, id, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
