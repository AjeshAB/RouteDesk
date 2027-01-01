//! `PUT /api/saved-replies/{id}`

use axum::{Json, extract::State};
use domain::saved_replies::{SavedReply, SavedReplyInput};
use services::saved_replies;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a saved reply.
#[utoipa::path(
    put,
    path = "/saved-replies/{id}",
    tag = "saved_replies",
    params(("id" = Uuid, Path)),
    request_body = SavedReplyInput,
    responses((status = 200, body = SavedReply), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_saved_reply(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<SavedReplyInput>,
) -> ApiResult<Json<SavedReply>> {
    Ok(Json(
        saved_replies::update_saved_reply(&state.ctx, &actor, id, body).await?,
    ))
}
