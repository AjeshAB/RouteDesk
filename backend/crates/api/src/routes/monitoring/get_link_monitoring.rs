//! `GET /api/links/{id}/monitoring`

use axum::{Json, extract::State};
use domain::monitoring::MonitoringDetails;
use services::monitoring;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Says how a link is monitored and where it stands.
#[utoipa::path(
    get,
    path = "/links/{id}/monitoring",
    tag = "monitoring",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = MonitoringDetails), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_link_monitoring(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<MonitoringDetails>> {
    Ok(Json(
        monitoring::get_link_monitoring(&state.ctx, &actor, id).await?,
    ))
}
