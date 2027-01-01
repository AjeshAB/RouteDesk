//! `GET /api/saved-replies`

use axum::{Json, extract::State};
use domain::saved_replies::SavedReply;
use services::saved_replies;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists every saved reply.
#[utoipa::path(
    get,
    path = "/saved-replies",
    tag = "saved_replies",
    responses((status = 200, body = [SavedReply]), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_saved_replies(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<SavedReply>>> {
    Ok(Json(
        saved_replies::list_saved_replies(&state.ctx, &actor).await?,
    ))
}
