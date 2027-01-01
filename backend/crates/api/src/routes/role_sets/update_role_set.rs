//! `PUT /api/role-sets/{id}`

use axum::{Json, extract::State};
use domain::roles::RoleSet;
use services::role_sets;
use uuid::Uuid;

use super::role_set_request::RoleSetRequest;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a role set. People who already have its roles keep them.
#[utoipa::path(
    put,
    path = "/role-sets/{id}",
    tag = "role sets",
    params(("id" = Uuid, Path)),
    request_body = RoleSetRequest,
    responses((status = 200, body = RoleSet), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_role_set(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<RoleSetRequest>,
) -> ApiResult<Json<RoleSet>> {
    let input = body.try_into()?;
    Ok(Json(
        role_sets::update_role_set(&state.ctx, &actor, id, &input).await?,
    ))
}
