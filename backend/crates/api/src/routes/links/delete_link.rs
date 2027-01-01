//! `DELETE /api/links/{id}`

use axum::{extract::State, http::StatusCode};
use services::links;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a link with its equipment, logins and contacts.
#[utoipa::path(
    delete,
    path = "/links/{id}",
    tag = "links",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_link(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    links::delete_link(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
