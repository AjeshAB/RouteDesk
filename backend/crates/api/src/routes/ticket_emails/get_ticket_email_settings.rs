//! `GET /api/ticket-email-settings`

use axum::{Json, extract::State};
use domain::ticket_emails::TicketEmailSettings;
use services::ticket_emails;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Loads what customers are emailed about.
#[utoipa::path(
    get,
    path = "/ticket-email-settings",
    tag = "ticket_emails",
    responses((status = 200, body = TicketEmailSettings), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_ticket_email_settings(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<TicketEmailSettings>> {
    Ok(Json(
        ticket_emails::get_ticket_email_settings(&state.ctx, &actor).await?,
    ))
}
