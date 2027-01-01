//! `GET /api/noc-wall/filter-choices`

use axum::{Json, extract::State};
use domain::monitoring::MonitorFilterChoices;
use services::noc_wall;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists what the wall can be filtered by.
#[utoipa::path(
    get,
    path = "/noc-wall/filter-choices",
    tag = "noc_wall",
    responses((status = 200, body = MonitorFilterChoices), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_wall_filter_choices(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<MonitorFilterChoices>> {
    Ok(Json(
        noc_wall::get_wall_filter_choices(&state.ctx, &actor).await?,
    ))
}
