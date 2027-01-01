//! `GET /api/sellers`

use axum::{Json, extract::State};
use domain::sellers::Seller;
use services::sellers;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists our own registrations, the default one first.
#[utoipa::path(
    get,
    path = "/sellers",
    tag = "sellers",
    responses((status = 200, body = Vec<Seller>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_sellers(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<Seller>>> {
    Ok(Json(sellers::list_sellers(&state.ctx, &actor).await?))
}
