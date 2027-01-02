//! `PUT /api/roles/{id}/two-factor`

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

/// Whether a role needs two-step sign-in.
#[derive(Deserialize, ToSchema)]
pub struct RoleTwoFactorRequest {
    /// True to make everybody with the role sign in with a code from an app.
    is_required: bool,
}

/// Says whether people with the role must use two-step sign-in. Works for the
/// Admin role too, for Admins.
#[utoipa::path(
    put,
    path = "/roles/{id}/two-factor",
    tag = "roles",
    params(("id" = Uuid, Path)),
    request_body = RoleTwoFactorRequest,
    responses((status = 200, body = RoleResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn require_two_factor(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<RoleTwoFactorRequest>,
) -> ApiResult<Json<RoleResponse>> {
    let role = roles::require_two_factor(&state.ctx, &actor, id, body.is_required).await?;
    Ok(Json(role.into()))
}
