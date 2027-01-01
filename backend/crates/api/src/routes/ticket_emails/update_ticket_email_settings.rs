//! `PUT /api/ticket-email-settings`

use axum::{Json, extract::State};
use domain::ticket_emails::{TicketEmailSettings, TicketEmailSettingsInput};
use services::ticket_emails;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Changes what customers are emailed about.
#[utoipa::path(
    put,
    path = "/ticket-email-settings",
    tag = "ticket_emails",
    request_body = TicketEmailSettingsInput,
    responses((status = 200, body = TicketEmailSettings), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket_email_settings(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketEmailSettingsInput>,
) -> ApiResult<Json<TicketEmailSettings>> {
    Ok(Json(
        ticket_emails::update_ticket_email_settings(&state.ctx, &actor, body).await?,
    ))
}
