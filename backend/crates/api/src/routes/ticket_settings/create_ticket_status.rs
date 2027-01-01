//! `POST /api/ticket-statuses`

use axum::{Json, extract::State, http::StatusCode};
use domain::tickets::{TicketStatus, TicketStatusInput};
use services::ticket_settings;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a status.
#[utoipa::path(
    post,
    path = "/ticket-statuses",
    tag = "ticket_settings",
    request_body = TicketStatusInput,
    responses((status = 201, body = TicketStatus), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_ticket_status(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketStatusInput>,
) -> ApiResult<(StatusCode, Json<TicketStatus>)> {
    let created = ticket_settings::create_ticket_status(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
