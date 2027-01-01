//! `GET /api/roles/{id}`

use axum::{Json, extract::State};
use services::roles;
use uuid::Uuid;

use super::role_response::RoleResponse;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Returns one role.
#[utoipa::path(
    get,
    path = "/roles/{id}",
    tag = "roles",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = RoleResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_role(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<RoleResponse>> {
    Ok(Json(roles::get_role(&state.ctx, &actor, id).await?.into()))
}
