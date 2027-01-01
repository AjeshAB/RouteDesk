//! `POST /api/locations`

use axum::{Json, extract::State, http::StatusCode};
use domain::locations::{Location, NewLocation};
use services::locations;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a location.
#[utoipa::path(
    post,
    path = "/locations",
    tag = "locations",
    request_body = NewLocation,
    responses((status = 201, body = Location), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_location(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<NewLocation>,
) -> ApiResult<(StatusCode, Json<Location>)> {
    let created = locations::create_location(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
