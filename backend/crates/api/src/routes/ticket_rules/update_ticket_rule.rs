//! `PUT /api/ticket-rules/{id}`

use axum::{Json, extract::State};
use domain::ticket_rules::{TicketRule, TicketRuleInput};
use services::ticket_rules;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, ApiPath, CurrentUser},
    state::AppState,
};

/// Changes a rule.
#[utoipa::path(
    put,
    path = "/ticket-rules/{id}",
    tag = "ticket_rules",
    params(("id" = Uuid, Path)),
    request_body = TicketRuleInput,
    responses((status = 200, body = TicketRule), (status = "4XX", body = ErrorBody)),
)]
pub async fn update_ticket_rule(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
    ApiJson(body): ApiJson<TicketRuleInput>,
) -> ApiResult<Json<TicketRule>> {
    Ok(Json(
        ticket_rules::update_ticket_rule(&state.ctx, &actor, id, body).await?,
    ))
}
