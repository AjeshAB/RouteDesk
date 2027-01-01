//! `GET /api/isps`

use axum::{Json, extract::State};
use domain::isps::Isp;
use services::isps;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists every ISP, by name.
#[utoipa::path(
    get,
    path = "/isps",
    tag = "isps",
    responses((status = 200, body = Vec<Isp>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_isps(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<Isp>>> {
    Ok(Json(isps::list_isps(&state.ctx, &actor).await?))
}
