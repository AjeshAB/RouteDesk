//! `GET /api/locations/{id}`

use axum::{Json, extract::State};
use domain::locations::Location;
use services::locations;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Returns a location.
#[utoipa::path(
    get,
    path = "/locations/{id}",
    tag = "locations",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Location), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_location(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Location>> {
    Ok(Json(locations::get_location(&state.ctx, &actor, id).await?))
}
