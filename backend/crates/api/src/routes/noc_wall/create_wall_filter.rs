//! `POST /api/noc-wall/filters`

use axum::{Json, extract::State, http::StatusCode};
use domain::noc_wall::{WallFilter, WallFilterInput};
use services::noc_wall;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Saves a new filter of the wall.
#[utoipa::path(
    post,
    path = "/noc-wall/filters",
    tag = "noc_wall",
    request_body = WallFilterInput,
    responses((status = 201, body = WallFilter), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_wall_filter(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<WallFilterInput>,
) -> ApiResult<(StatusCode, Json<WallFilter>)> {
    let filter = noc_wall::create_wall_filter(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(filter)))
}
