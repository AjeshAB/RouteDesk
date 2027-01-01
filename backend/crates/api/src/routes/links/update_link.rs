//! `PUT /api/links/{id}`

use axum::{Json, extract::State};
use domain::links::{Link, LinkInput};
use services::links;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes the details of a link.
#[utoipa::path(
    put,
    path = "/links/{id}",
    tag = "links",
    params(("id" = Uuid, Path)),
    request_body = LinkInput,
    responses((status = 200, body = Link), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_link(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<LinkInput>,
) -> ApiResult<Json<Link>> {
    Ok(Json(
        links::update_link(&state.ctx, &actor, id, body).await?,
    ))
}
