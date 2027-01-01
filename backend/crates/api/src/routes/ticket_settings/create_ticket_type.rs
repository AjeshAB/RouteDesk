//! `POST /api/ticket-types`

use axum::{Json, extract::State, http::StatusCode};
use domain::tickets::{TicketType, TicketTypeInput};
use services::ticket_settings;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a ticket type.
#[utoipa::path(
    post,
    path = "/ticket-types",
    tag = "ticket_settings",
    request_body = TicketTypeInput,
    responses((status = 201, body = TicketType), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_ticket_type(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketTypeInput>,
) -> ApiResult<(StatusCode, Json<TicketType>)> {
    let created = ticket_settings::create_ticket_type(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
