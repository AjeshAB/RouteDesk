//! `GET /api/ticket-fields`

use axum::{Json, extract::State};
use domain::tickets::TicketField;
use services::tickets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists what tickets can be filtered, sorted and grouped by.
#[utoipa::path(
    get,
    path = "/ticket-fields",
    tag = "tickets",
    responses((status = 200, body = Vec<TicketField>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_ticket_fields(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<TicketField>>> {
    Ok(Json(tickets::list_ticket_fields(&state.ctx, &actor).await?))
}
