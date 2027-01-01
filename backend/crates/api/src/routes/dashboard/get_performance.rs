//! `GET /api/dashboard/performance`

use axum::{Json, extract::State};
use domain::dashboard::CustomerPerformance;
use services::dashboard;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// How the customer's links and sites did in the last 30 days, and what to expect.
#[utoipa::path(
    get,
    path = "/dashboard/performance",
    tag = "dashboard",
    responses((status = 200, body = CustomerPerformance), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_performance(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<CustomerPerformance>> {
    Ok(Json(dashboard::get_performance(&state.ctx, &actor).await?))
}
