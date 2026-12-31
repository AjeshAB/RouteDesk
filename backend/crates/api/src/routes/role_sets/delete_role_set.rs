//! `DELETE /api/role-sets/{id}`

use axum::{extract::State, http::StatusCode};
use services::role_sets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a role set. People who already have its roles keep them.
#[utoipa::path(
    delete,
    path = "/role-sets/{id}",
    tag = "role sets",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_role_set(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    role_sets::delete_role_set(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
