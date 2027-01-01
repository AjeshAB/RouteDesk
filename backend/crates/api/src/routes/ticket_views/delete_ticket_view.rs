//! `DELETE /api/ticket-views/{id}`

use axum::{extract::State, http::StatusCode};
use services::ticket_views;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Removes a saved view.
#[utoipa::path(
    delete,
    path = "/ticket-views/{id}",
    tag = "ticket_views",
    params(("id" = Uuid, Path)),
    responses((status = 204), (status = "4XX", body = ErrorBody)),
)]
pub async fn delete_ticket_view(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<StatusCode> {
    ticket_views::delete_ticket_view(&state.ctx, &actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
