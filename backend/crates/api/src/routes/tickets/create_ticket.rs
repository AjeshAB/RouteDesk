//! `POST /api/tickets`

use axum::{Json, extract::State, http::StatusCode};
use domain::tickets::{Ticket, TicketInput};
use services::tickets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Raises a ticket.
#[utoipa::path(
    post,
    path = "/tickets",
    tag = "tickets",
    request_body = TicketInput,
    responses((status = 201, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketInput>,
) -> ApiResult<(StatusCode, Json<Ticket>)> {
    let created = tickets::create_ticket(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
