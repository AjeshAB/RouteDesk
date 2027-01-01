//! `GET /api/links/{id}/analytics`

use axum::{Json, extract::State};
use domain::monitoring::{AnalyticsRange, LinkAnalytics};
use serde::Deserialize;
use services::monitoring;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, ApiQuery, CurrentUser},
    state::AppState,
};

/// Chooses the time.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct LinkAnalyticsQuery {
    /// How far to look back.
    range: AnalyticsRange,
}

/// Returns uptime, outages, latency, packet loss and jitter of a link.
#[utoipa::path(
    get,
    path = "/links/{id}/analytics",
    tag = "monitoring",
    params(("id" = Uuid, Path), LinkAnalyticsQuery),
    responses((status = 200, body = LinkAnalytics), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_link_analytics(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiQuery(query): ApiQuery<LinkAnalyticsQuery>,
) -> ApiResult<Json<LinkAnalytics>> {
    Ok(Json(
        monitoring::get_link_analytics(&state.ctx, &actor, id, query.range).await?,
    ))
}
