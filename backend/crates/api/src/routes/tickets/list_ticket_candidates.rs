//! `GET /api/tickets/{id}/candidates`

use axum::{Json, extract::State};
use domain::tickets::TicketCandidate;
use services::tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Lists who can be assigned to a ticket.
#[utoipa::path(
    get,
    path = "/tickets/{id}/candidates",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Vec<TicketCandidate>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_ticket_candidates(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Vec<TicketCandidate>>> {
    Ok(Json(
        tickets::list_ticket_candidates(&state.ctx, &actor, id).await?,
    ))
}
