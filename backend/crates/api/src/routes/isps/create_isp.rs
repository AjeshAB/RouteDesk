//! `POST /api/isps`

use axum::{Json, extract::State, http::StatusCode};
use domain::isps::{Isp, IspInput};
use services::isps;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds an ISP.
#[utoipa::path(
    post,
    path = "/isps",
    tag = "isps",
    request_body = IspInput,
    responses((status = 201, body = Isp), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_isp(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<IspInput>,
) -> ApiResult<(StatusCode, Json<Isp>)> {
    let created = isps::create_isp(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
