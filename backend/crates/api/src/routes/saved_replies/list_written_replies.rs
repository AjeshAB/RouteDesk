//! `GET /api/tickets/{id}/saved-replies`

use axum::{Json, extract::State};
use domain::saved_replies::SavedReply;
use services::saved_replies;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Lists the saved replies, filled in for a ticket.
#[utoipa::path(
    get,
    path = "/tickets/{id}/saved-replies",
    tag = "saved_replies",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = [SavedReply]), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_written_replies(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Vec<SavedReply>>> {
    Ok(Json(
        saved_replies::list_written_replies(&state.ctx, &actor, id).await?,
    ))
}
