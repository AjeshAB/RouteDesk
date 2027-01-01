//! `PUT /api/links/{id}/monitoring`

use axum::{Json, extract::State};
use domain::monitoring::{MonitorInput, MonitoringDetails};
use services::monitoring;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Switches the monitoring of a link on or off, or changes the address it pings.
#[utoipa::path(
    put,
    path = "/links/{id}/monitoring",
    tag = "monitoring",
    params(("id" = Uuid, Path)),
    request_body = MonitorInput,
    responses((status = 200, body = MonitoringDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn set_link_monitor(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(input): ApiJson<MonitorInput>,
) -> ApiResult<Json<MonitoringDetails>> {
    Ok(Json(
        monitoring::set_link_monitor(&state.ctx, &actor, id, input).await?,
    ))
}
