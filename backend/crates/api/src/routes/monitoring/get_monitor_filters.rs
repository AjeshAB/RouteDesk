//! `GET /api/monitoring/filters`

use axum::{Json, extract::State};
use domain::monitoring::MonitorFilterChoices;
use services::monitoring;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists what links can be filtered by.
#[utoipa::path(
    get,
    path = "/monitoring/filters",
    tag = "monitoring",
    responses((status = 200, body = MonitorFilterChoices), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_monitor_filters(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<MonitorFilterChoices>> {
    Ok(Json(
        monitoring::get_monitor_filters(&state.ctx, &actor).await?,
    ))
}
