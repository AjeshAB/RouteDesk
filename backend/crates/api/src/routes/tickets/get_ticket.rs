//! `GET /api/tickets/{id}`

use axum::{Json, extract::State};
use domain::tickets::Ticket;
use services::tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Returns a ticket.
#[utoipa::path(
    get,
    path = "/tickets/{id}",
    tag = "tickets",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = Ticket), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<Ticket>> {
    Ok(Json(tickets::get_ticket(&state.ctx, &actor, id).await?))
}
