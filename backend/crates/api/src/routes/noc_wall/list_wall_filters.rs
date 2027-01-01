//! `GET /api/noc-wall/filters`

use axum::{Json, extract::State};
use domain::noc_wall::WallFilter;
use services::noc_wall;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists the shared filters of the wall and one's own.
#[utoipa::path(
    get,
    path = "/noc-wall/filters",
    tag = "noc_wall",
    responses((status = 200, body = Vec<WallFilter>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_wall_filters(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<WallFilter>>> {
    Ok(Json(noc_wall::list_wall_filters(&state.ctx, &actor).await?))
}
