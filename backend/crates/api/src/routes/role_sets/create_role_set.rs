//! `POST /api/role-sets`

use axum::{Json, extract::State, http::StatusCode};
use domain::roles::RoleSet;
use services::role_sets;

use super::role_set_request::RoleSetRequest;
use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a role set.
#[utoipa::path(
    post,
    path = "/role-sets",
    tag = "role sets",
    request_body = RoleSetRequest,
    responses((status = 201, body = RoleSet), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_role_set(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<RoleSetRequest>,
) -> ApiResult<(StatusCode, Json<RoleSet>)> {
    let set = role_sets::create_role_set(&state.ctx, &actor, &body.try_into()?).await?;
    Ok((StatusCode::CREATED, Json(set)))
}
