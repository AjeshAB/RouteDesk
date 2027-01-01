//! `GET /api/links/{id}/stages`

use axum::{Json, extract::State};
use domain::links::{Stage, StageEvent, StageMove};
use serde::Serialize;
use services::links;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// The way of a link so far, and where it can go from here.
#[derive(Serialize, ToSchema)]
pub struct LinkStagesResponse {
    /// Stage now.
    stage: Stage,
    /// Steps that the signed-in person can take.
    moves: Vec<StageMove>,
    /// Steps taken, newest first.
    events: Vec<StageEvent>,
}

/// Returns the steps a link took, and those that the person can take next.
#[utoipa::path(
    get,
    path = "/links/{id}/stages",
    tag = "links",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = LinkStagesResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_link_stages(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<LinkStagesResponse>> {
    let stages = links::list_link_stages(&state.ctx, &actor, id).await?;
    Ok(Json(LinkStagesResponse {
        stage: stages.stage,
        moves: stages.moves,
        events: stages.events,
    }))
}
