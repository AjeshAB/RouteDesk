//! `GET /api/countries`

use axum::{Json, extract::State};
use domain::places::Country;
use services::reference;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists countries with their states.
#[utoipa::path(
    get,
    path = "/countries",
    tag = "reference",
    responses((status = 200, body = Vec<Country>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_countries(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<Country>>> {
    Ok(Json(reference::list_countries(&state.ctx, &actor).await?))
}
