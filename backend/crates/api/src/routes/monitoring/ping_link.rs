//! `POST /api/links/{id}/ping`

use axum::{Json, extract::State};
use domain::monitoring::LinkCheck;
use services::monitoring;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Pings a link now and returns every answer. Takes about 5 seconds.
#[utoipa::path(
    post,
    path = "/links/{id}/ping",
    tag = "monitoring",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = LinkCheck), (status = "4XX", body = ErrorBody)),
)]
pub async fn ping_link(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<LinkCheck>> {
    Ok(Json(monitoring::ping_link(&state.ctx, &actor, id).await?))
}
