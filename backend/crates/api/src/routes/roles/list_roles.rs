//! `GET /api/roles`

use axum::{Json, extract::State};
use services::roles;

use super::role_response::RoleResponse;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists every role.
#[utoipa::path(
    get,
    path = "/roles",
    tag = "roles",
    responses((status = 200, body = Vec<RoleResponse>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_roles(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<RoleResponse>>> {
    let roles = roles::list_roles(&state.ctx, &actor).await?;
    Ok(Json(roles.into_iter().map(RoleResponse::from).collect()))
}
