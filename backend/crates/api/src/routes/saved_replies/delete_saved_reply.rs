//! `DELETE /api/saved-replies/{id}`

use axum::{extract::State, http::StatusCode};
use services::saved_replies;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a saved reply.
#[utoipa::path(
    delete,
    path = "/saved-replies/{id}",
    tag = "saved_replies",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_saved_reply(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    saved_replies::delete_saved_reply(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
