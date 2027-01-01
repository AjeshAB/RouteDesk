//! `DELETE /api/sellers/{id}`

use axum::{extract::State, http::StatusCode};
use services::sellers;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a registration that no invoice names.
#[utoipa::path(
    delete,
    path = "/sellers/{id}",
    tag = "sellers",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_seller(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    sellers::delete_seller(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
