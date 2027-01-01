//! `GET /api/customer-tickets`

use axum::{Json, extract::State};
use domain::{
    shared::{Page, PageRequest},
    tickets::{CustomerTicket, StatusGroup},
};
use serde::Deserialize;
use services::customer_tickets::{self, CustomerTicketFilter};
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Limits the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListCustomerTicketsQuery {
    /// Part of a code, subject or location.
    search: Option<String>,
    /// Only tickets whose status means this.
    group: Option<StatusGroup>,
    /// Only tickets about this link.
    link_id: Option<Uuid>,
    /// Only tickets about this location.
    location_id: Option<Uuid>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists the tickets that a customer sees, newest first.
#[utoipa::path(
    get,
    path = "/customer-tickets",
    tag = "customer tickets",
    params(ListCustomerTicketsQuery),
    responses((status = 200, body = Page<CustomerTicket>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_customer_tickets(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListCustomerTicketsQuery>,
) -> ApiResult<Json<Page<CustomerTicket>>> {
    let filter = CustomerTicketFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        group: query.group,
        link_id: query.link_id,
        location_id: query.location_id,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        customer_tickets::list_customer_tickets(&state.ctx, &actor, &filter, page).await?,
    ))
}
