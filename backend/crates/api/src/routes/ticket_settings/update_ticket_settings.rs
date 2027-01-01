//! `PUT /api/ticket-settings`

use axum::{Json, extract::State};
use domain::tickets::{TicketSettings, TicketSettingsInput};
use services::ticket_settings;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Changes the settings that apply to every ticket.
#[utoipa::path(
    put,
    path = "/ticket-settings",
    tag = "ticket_settings",
    request_body = TicketSettingsInput,
    responses((status = 200, body = TicketSettings), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket_settings(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketSettingsInput>,
) -> ApiResult<Json<TicketSettings>> {
    Ok(Json(
        ticket_settings::update_ticket_settings(&state.ctx, &actor, body).await?,
    ))
}
