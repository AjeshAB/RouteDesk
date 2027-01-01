//! `POST /api/links`

use axum::{Json, extract::State, http::StatusCode};
use domain::links::{Link, NewLink};
use services::links;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a link.
#[utoipa::path(
    post,
    path = "/links",
    tag = "links",
    request_body = NewLink,
    responses((status = 201, body = Link), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_link(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<NewLink>,
) -> ApiResult<(StatusCode, Json<Link>)> {
    let created = links::create_link(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
