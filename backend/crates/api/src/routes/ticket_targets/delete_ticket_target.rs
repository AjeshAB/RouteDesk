//! `DELETE /api/ticket-targets/{id}`

use axum::{extract::State, http::StatusCode};
use services::ticket_targets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a target.
#[utoipa::path(
    delete,
    path = "/ticket-targets/{id}",
    tag = "ticket_targets",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_ticket_target(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    ticket_targets::delete_ticket_target(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
