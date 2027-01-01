//! `POST /api/links/{id}/stages`

use axum::{Json, extract::State};
use domain::links::{Link, StageChange};
use services::links;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Moves a link to another stage.
#[utoipa::path(
    post,
    path = "/links/{id}/stages",
    tag = "links",
    params(("id" = Uuid, Path)),
    request_body = StageChange,
    responses((status = 200, body = Link), (status = "4XX", body = ErrorBody)),
)]
pub async fn move_link(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<StageChange>,
) -> ApiResult<Json<Link>> {
    Ok(Json(links::move_link(&state.ctx, &actor, id, body).await?))
}
