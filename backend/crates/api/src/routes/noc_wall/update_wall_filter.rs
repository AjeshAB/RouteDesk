//! `PUT /api/noc-wall/filters/{id}`

use axum::{Json, extract::State};
use domain::noc_wall::{WallFilter, WallFilterInput};
use services::noc_wall;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a saved filter of the wall.
#[utoipa::path(
    put,
    path = "/noc-wall/filters/{id}",
    tag = "noc_wall",
    params(("id" = Uuid, Path)),
    request_body = WallFilterInput,
    responses((status = 200, body = WallFilter), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_wall_filter(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<WallFilterInput>,
) -> ApiResult<Json<WallFilter>> {
    Ok(Json(
        noc_wall::update_wall_filter(&state.ctx, &actor, id, body).await?,
    ))
}
