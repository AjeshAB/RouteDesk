//! `POST /api/ticket-priorities`

use axum::{Json, extract::State, http::StatusCode};
use domain::tickets::{TicketPriority, TicketPriorityInput};
use services::ticket_settings;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a priority.
#[utoipa::path(
    post,
    path = "/ticket-priorities",
    tag = "ticket_settings",
    request_body = TicketPriorityInput,
    responses((status = 201, body = TicketPriority), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_ticket_priority(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketPriorityInput>,
) -> ApiResult<(StatusCode, Json<TicketPriority>)> {
    let created = ticket_settings::create_ticket_priority(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
