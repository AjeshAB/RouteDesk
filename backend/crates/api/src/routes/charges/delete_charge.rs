//! `DELETE /api/charges/{id}`

use axum::{extract::State, http::StatusCode};
use services::charges;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a charge that was never invoiced.
#[utoipa::path(
    delete,
    path = "/charges/{id}",
    tag = "charges",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_charge(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    charges::delete_charge(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
