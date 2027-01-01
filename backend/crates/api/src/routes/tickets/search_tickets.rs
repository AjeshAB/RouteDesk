//! `POST /api/tickets/search`

use axum::{Json, extract::State};
use domain::{
    shared::{Page, PageRequest},
    tickets::{Ticket, TicketPlace, TicketQuery},
};
use serde::Deserialize;
use services::tickets;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Which tickets to list. Sent as a body, because filters are too long for an
/// address.
#[derive(Deserialize, ToSchema)]
pub struct SearchTicketsRequest {
    /// Filters and order.
    query: TicketQuery,
    /// Only tickets about one record.
    #[serde(default)]
    place: TicketPlace,
    /// Minutes that the reader's clock is ahead of UTC. Decides what "today" is.
    #[serde(default)]
    utc_offset_minutes: i32,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists tickets that match.
#[utoipa::path(
    post,
    path = "/tickets/search",
    tag = "tickets",
    request_body = SearchTicketsRequest,
    responses((status = 200, body = Page<Ticket>), (status = "4XX", body = ErrorBody)),
)]
pub async fn search_tickets(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<SearchTicketsRequest>,
) -> ApiResult<Json<Page<Ticket>>> {
    let page = PageRequest::new(body.page, body.page_size);
    let found = tickets::search_tickets(
        &state.ctx,
        &actor,
        &body.query,
        body.place,
        body.utc_offset_minutes,
        page,
    )
    .await?;
    Ok(Json(found))
}
