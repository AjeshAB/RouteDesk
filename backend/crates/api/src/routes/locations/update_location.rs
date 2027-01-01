//! `PUT /api/locations/{id}`

use axum::{Json, extract::State};
use domain::locations::{Location, LocationInput};
use services::locations;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes the details of a location.
#[utoipa::path(
    put,
    path = "/locations/{id}",
    tag = "locations",
    params(("id" = Uuid, Path)),
    request_body = LocationInput,
    responses((status = 200, body = Location), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_location(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<LocationInput>,
) -> ApiResult<Json<Location>> {
    Ok(Json(
        locations::update_location(&state.ctx, &actor, id, body).await?,
    ))
}
