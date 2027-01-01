//! `GET /api/customer-ticket-types`

use axum::{Json, extract::State};
use domain::tickets::CustomerTicketType;
use services::customer_tickets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
    state::AppState,
};

/// Lists what customers can raise tickets for.
#[utoipa::path(
    get,
    path = "/customer-ticket-types",
    tag = "customer tickets",
    responses((status = 200, body = Vec<CustomerTicketType>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_customer_ticket_types(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<CustomerTicketType>>> {
    let found = customer_tickets::list_customer_ticket_types(&state.ctx, &actor).await?;
    Ok(Json(found))
}
