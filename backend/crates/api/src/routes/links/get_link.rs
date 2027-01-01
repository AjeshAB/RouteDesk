//! `GET /api/links/{id}`

use axum::{Json, extract::State};
use domain::links::Link;
use services::links;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Returns a link.
#[utoipa::path(
    get,
    path = "/links/{id}",
    tag = "links",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Link), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_link(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Link>> {
    Ok(Json(links::get_link(&state.ctx, &actor, id).await?))
}
