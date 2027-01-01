//! `POST /api/ticket-rules`

use axum::{Json, extract::State, http::StatusCode};
use domain::ticket_rules::{TicketRule, TicketRuleInput};
use services::ticket_rules;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Adds a rule.
#[utoipa::path(
    post,
    path = "/ticket-rules",
    tag = "ticket_rules",
    request_body = TicketRuleInput,
    responses((status = 201, body = TicketRule), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_ticket_rule(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketRuleInput>,
) -> ApiResult<(StatusCode, Json<TicketRule>)> {
    let created = ticket_rules::create_ticket_rule(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
