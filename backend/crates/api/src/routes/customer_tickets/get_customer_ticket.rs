//! `GET /api/customer-tickets/{id}`

use axum::{Json, extract::State};
use domain::tickets::CustomerTicket;
use services::customer_tickets;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiPath, CurrentUser},
    state::AppState,
};

/// Shows a ticket to its customer.
#[utoipa::path(
    get,
    path = "/customer-tickets/{id}",
    tag = "customer tickets",
    params(("id" = Uuid, Path)),
    responses((status = 200, body = CustomerTicket), (status = "4XX", body = ErrorBody)),
)]
pub async fn get_customer_ticket(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiPath(id): ApiPath<Uuid>,
) -> ApiResult<Json<CustomerTicket>> {
    let found = customer_tickets::get_customer_ticket(&state.ctx, &actor, id).await?;
    Ok(Json(found))
}
