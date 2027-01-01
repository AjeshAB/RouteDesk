//! `GET /api/ticket-options`

use axum::{Json, extract::State};
use domain::tickets::TicketOptions;
use services::ticket_settings;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Returns the statuses, types, priorities and other lists of tickets.
#[utoipa::path(
    get,
    path = "/ticket-options",
    tag = "ticket_settings",
    responses((status = 200, body = TicketOptions), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_ticket_options(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<TicketOptions>> {
    Ok(Json(
        ticket_settings::get_ticket_options(&state.ctx, &actor).await?,
    ))
}
