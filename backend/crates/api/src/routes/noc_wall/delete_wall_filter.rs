//! `DELETE /api/noc-wall/filters/{id}`

use axum::{extract::State, http::StatusCode};
use services::noc_wall;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a saved filter of the wall.
#[utoipa::path(
    delete,
    path = "/noc-wall/filters/{id}",
    tag = "noc_wall",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_wall_filter(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    noc_wall::delete_wall_filter(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
