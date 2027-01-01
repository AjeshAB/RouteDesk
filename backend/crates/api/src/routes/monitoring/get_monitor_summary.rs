//! `GET /api/monitoring/summary`

use axum::{Json, extract::State};
use domain::monitoring::MonitorSummary;
use services::monitoring;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Counts links by status.
#[utoipa::path(
    get,
    path = "/monitoring/summary",
    tag = "monitoring",
    responses((status = 200, body = MonitorSummary), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_monitor_summary(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<MonitorSummary>> {
    Ok(Json(
        monitoring::get_monitor_summary(&state.ctx, &actor).await?,
    ))
}
