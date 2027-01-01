//! `GET /api/isps/{id}`

use axum::{Json, extract::State};
use domain::isps::Isp;
use services::isps;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Returns an ISP.
#[utoipa::path(
    get,
    path = "/isps/{id}",
    tag = "isps",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Isp), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_isp(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Isp>> {
    Ok(Json(isps::get_isp(&state.ctx, &actor, id).await?))
}
