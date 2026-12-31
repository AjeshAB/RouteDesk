//! `PUT /api/roles/{id}`

use axum::{Json, extract::State};
use serde::Deserialize;
use services::roles;
use utoipa::ToSchema;
use uuid::Uuid;

use super::role_response::RoleResponse;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// New details of a role.
#[derive(Deserialize, ToSchema)]
pub struct UpdateRoleRequest {
    /// Unique name.
    name: String,
    /// What the role is for. May be empty.
    description: String,
    /// Permission keys, from `GET /api/modules`.
    permissions: Vec<String>,
}

/// Changes a role's name, description and permissions.
#[utoipa::path(
    put,
    path = "/roles/{id}",
    tag = "roles",
    params(("id" = Uuid, Path)),
    request_body = UpdateRoleRequest,
    responses((status = 200, body = RoleResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_role(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<UpdateRoleRequest>,
) -> ApiResult<Json<RoleResponse>> {
    let role = roles::update_role(
        &state.ctx,
        &actor,
        id,
        &body.name,
        &body.description,
        &body.permissions,
    )
    .await?;
    Ok(Json(role.into()))
}
