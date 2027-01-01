//! `GET /api/ticket-people`

use axum::{Json, extract::State};
use domain::tickets::TicketCandidate;
use services::tickets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists everyone who can work on tickets.
#[utoipa::path(
    get,
    path = "/ticket-people",
    tag = "tickets",
    responses((status = 200, body = Vec<TicketCandidate>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_ticket_people(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<TicketCandidate>>> {
    Ok(Json(tickets::list_ticket_people(&state.ctx, &actor).await?))
}
