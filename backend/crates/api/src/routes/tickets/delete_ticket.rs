//! `DELETE /api/tickets/{id}`

use axum::{extract::State, http::StatusCode};
use services::tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a ticket with its timeline and files.
#[utoipa::path(
    delete,
    path = "/tickets/{id}",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    tickets::delete_ticket(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
