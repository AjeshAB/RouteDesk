//! `PUT /api/tickets/{id}`

use axum::{Json, extract::State};
use domain::tickets::{Ticket, TicketInput};
use services::tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a ticket.
#[utoipa::path(
    put,
    path = "/tickets/{id}",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    request_body = TicketInput,
    responses((status = 200, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketInput>,
) -> ApiResult<Json<Ticket>> {
    Ok(Json(
        tickets::update_ticket(&state.ctx, &actor, id, body).await?,
    ))
}
