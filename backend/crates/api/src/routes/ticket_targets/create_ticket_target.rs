//! `POST /api/ticket-targets`

use axum::{Json, extract::State, http::StatusCode};
use domain::ticket_targets::{TicketTarget, TicketTargetInput};
use services::ticket_targets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a target.
#[utoipa::path(
    post,
    path = "/ticket-targets",
    tag = "ticket_targets",
    request_body = TicketTargetInput,
    responses((status = 201, body = TicketTarget), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_ticket_target(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketTargetInput>,
) -> ApiResult<(StatusCode, Json<TicketTarget>)> {
    let created = ticket_targets::create_ticket_target(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
