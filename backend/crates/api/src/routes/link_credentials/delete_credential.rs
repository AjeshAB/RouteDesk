//! `DELETE /api/credentials/{id}`

use axum::{extract::State, http::StatusCode};
use services::link_credentials;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a login and its passwords.
#[utoipa::path(
    delete,
    path = "/credentials/{id}",
    tag = "link_credentials",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_credential(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    link_credentials::delete_credential(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
