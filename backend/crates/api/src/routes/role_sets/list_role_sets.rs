//! `GET /api/role-sets`

use axum::{Json, extract::State};
use domain::roles::RoleSet;
use services::role_sets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists every role set.
#[utoipa::path(
    get,
    path = "/role-sets",
    tag = "role sets",
    responses((status = 200, body = Vec<RoleSet>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_role_sets(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<RoleSet>>> {
    Ok(Json(role_sets::list_role_sets(&state.ctx, &actor).await?))
}
