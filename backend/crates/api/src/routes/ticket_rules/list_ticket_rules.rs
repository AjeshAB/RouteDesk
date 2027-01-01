//! `GET /api/ticket-rules`

use axum::{Json, extract::State};
use domain::ticket_rules::TicketRule;
use services::ticket_rules;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists every rule.
#[utoipa::path(
    get,
    path = "/ticket-rules",
    tag = "ticket_rules",
    responses((status = 200, body = [TicketRule]), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_ticket_rules(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<TicketRule>>> {
    Ok(Json(
        ticket_rules::list_ticket_rules(&state.ctx, &actor).await?,
    ))
}
