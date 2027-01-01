//! `POST /api/customer-tickets`

use axum::{Json, extract::State, http::StatusCode};
use domain::tickets::{CustomerTicket, CustomerTicketInput};
use services::customer_tickets;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Raises a ticket as a customer.
#[utoipa::path(
    post,
    path = "/customer-tickets",
    tag = "customer tickets",
    request_body = CustomerTicketInput,
    responses((status = 201, body = CustomerTicket), (status = "4XX", body = ErrorBody)),
)]
pub async fn create_customer_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<CustomerTicketInput>,
) -> ApiResult<(StatusCode, Json<CustomerTicket>)> {
    let created = customer_tickets::create_customer_ticket(&state.ctx, &actor, body).await?;
    Ok((StatusCode::CREATED, Json(created)))
}
