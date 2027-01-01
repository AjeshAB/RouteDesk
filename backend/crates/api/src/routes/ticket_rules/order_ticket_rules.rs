//! `PUT /api/ticket-rules/order`

use axum::{Json, extract::State};
use domain::ticket_rules::TicketRule;
use serde::Deserialize;
use services::ticket_rules;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// The order in which rules act.
#[derive(Deserialize, ToSchema)]
pub struct TicketRuleOrder {
    /// Every rule, the first one first.
    ids: Vec<Uuid>,
}

/// Puts the rules in another order.
#[utoipa::path(
    put,
    path = "/ticket-rules/order",
    tag = "ticket_rules",
    request_body = TicketRuleOrder,
    responses((status = 200, body = [TicketRule]), (status = "4XX", body = ErrorBody)),
)]
pub async fn order_ticket_rules(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<TicketRuleOrder>,
) -> ApiResult<Json<Vec<TicketRule>>> {
    Ok(Json(
        ticket_rules::order_ticket_rules(&state.ctx, &actor, body.ids).await?,
    ))
}
