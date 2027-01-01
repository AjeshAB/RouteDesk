//! `POST /api/saved-replies`

use axum::{Json, extract::State, http::StatusCode};
use domain::saved_replies::{SavedReply, SavedReplyInput};
use services::saved_replies;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a saved reply.
#[utoipa::path(
    post,
    path = "/saved-replies",
    tag = "saved_replies",
    request_body = SavedReplyInput,
    responses((status = 201, body = SavedReply), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_saved_reply(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<SavedReplyInput>,
) -> ApiResult<(StatusCode, Json<SavedReply>)> {
    let created = saved_replies::create_saved_reply(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
