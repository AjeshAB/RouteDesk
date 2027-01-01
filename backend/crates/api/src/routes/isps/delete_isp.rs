//! `DELETE /api/isps/{id}`

use axum::{extract::State, http::StatusCode};
use services::isps;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes an ISP that nothing depends on.
#[utoipa::path(
    delete,
    path = "/isps/{id}",
    tag = "isps",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_isp(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    isps::delete_isp(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
