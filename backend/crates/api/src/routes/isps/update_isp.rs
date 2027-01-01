//! `PUT /api/isps/{id}`

use axum::{Json, extract::State};
use domain::isps::{Isp, IspInput};
use services::isps;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes an ISP.
#[utoipa::path(
    put,
    path = "/isps/{id}",
    tag = "isps",
    params(("id" = Uuid, Path)),
    request_body = IspInput,
    responses((status = 200, body = Isp), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_isp(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<IspInput>,
) -> ApiResult<Json<Isp>> {
    Ok(Json(isps::update_isp(&state.ctx, &actor, id, body).await?))
}
