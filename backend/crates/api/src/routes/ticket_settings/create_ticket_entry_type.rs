//! `POST /api/ticket-entry-types`

use axum::{Json, extract::State, http::StatusCode};
use domain::tickets::{TicketEntryType, TicketEntryTypeInput};
use services::ticket_settings;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a kind of entry.
#[utoipa::path(
    post,
    path = "/ticket-entry-types",
    tag = "ticket_settings",
    request_body = TicketEntryTypeInput,
    responses((status = 201, body = TicketEntryType), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_ticket_entry_type(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketEntryTypeInput>,
) -> ApiResult<(StatusCode, Json<TicketEntryType>)> {
    let created = ticket_settings::create_ticket_entry_type(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
