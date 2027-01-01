//! `DELETE /api/equipment/{id}`

use axum::{extract::State, http::StatusCode};
use services::link_equipment;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a device.
#[utoipa::path(
    delete,
    path = "/equipment/{id}",
    tag = "link_equipment",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_equipment(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    link_equipment::delete_equipment(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
