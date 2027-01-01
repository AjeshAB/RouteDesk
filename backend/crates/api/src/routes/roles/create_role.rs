//! `POST /api/roles`

use axum::{Json, extract::State, http::StatusCode};
use domain::{access::Portal, roles::RoleInput};
use serde::Deserialize;
use services::roles;
use utoipa::ToSchema;

use super::role_response::RoleResponse;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Details of a new role.
#[derive(Deserialize, ToSchema)]
pub struct CreateRoleRequest {
    /// Unique name.
    name: String,
    /// What the role is for. May be empty.
    description: String,
    /// Portal the role opens. Cannot be changed later.
    portal: Portal,
    /// Permission keys, from `GET /api/modules`.
    permissions: Vec<String>,
}

/// Adds a role.
#[utoipa::path(
    post,
    path = "/roles",
    tag = "roles",
    request_body = CreateRoleRequest,
    responses((status = 201, body = RoleResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_role(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<CreateRoleRequest>,
) -> ApiResult<(StatusCode, Json<RoleResponse>)> {
    let input = RoleInput::new(
        &body.name,
        &body.description,
        &body.permissions,
        body.portal,
    )?;
    let role = roles::create_role(&state.ctx, &actor, body.portal, &input).await?;
    Ok((StatusCode::CREATED, Json(role.into())))
}
