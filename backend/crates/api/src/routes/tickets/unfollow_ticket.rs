//! `DELETE /api/tickets/{id}/following`

use axum::{Json, extract::State};
use domain::tickets::Ticket;
use services::tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Ends that the person follows a ticket.
#[utoipa::path(
    delete,
    path = "/tickets/{id}/following",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn unfollow_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Ticket>> {
    Ok(Json(
        tickets::follow_ticket(&state.ctx, &actor, id, false).await?,
    ))
}
