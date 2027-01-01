//! `GET /api/dashboard`

use axum::{Json, extract::State};
use domain::dashboard::CustomerDashboard;
use services::dashboard;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// The customer's sites and links as they are now.
#[utoipa::path(
    get,
    path = "/dashboard",
    tag = "dashboard",
    responses((status = 200, body = CustomerDashboard), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_dashboard(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<CustomerDashboard>> {
    Ok(Json(dashboard::get_dashboard(&state.ctx, &actor).await?))
}
