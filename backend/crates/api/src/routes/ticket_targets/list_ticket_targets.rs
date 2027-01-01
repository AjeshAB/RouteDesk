//! `GET /api/ticket-targets`

use axum::{Json, extract::State};
use domain::ticket_targets::TicketTarget;
use services::ticket_targets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists every target.
#[utoipa::path(
    get,
    path = "/ticket-targets",
    tag = "ticket_targets",
    responses((status = 200, body = [TicketTarget]), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_ticket_targets(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<TicketTarget>>> {
    Ok(Json(
        ticket_targets::list_ticket_targets(&state.ctx, &actor).await?,
    ))
}
