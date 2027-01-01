//! `GET /api/tickets`

use axum::{Json, extract::State};
use domain::{
    shared::{Page, PageRequest},
    tickets::{Ticket, TicketFilter},
};
use serde::Deserialize;
use services::tickets;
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
pub struct ListTicketsQuery {
    /// Part of a code, subject, project, location, link code or circuit.
    search: Option<String>,
    /// Only tickets that are done, or only those that are not.
    is_resolved: Option<bool>,
    /// Only tickets with this status.
    status_id: Option<Uuid>,
    /// Only tickets of this type.
    type_id: Option<Uuid>,
    /// Only tickets with this priority.
    priority_id: Option<Uuid>,
    /// Only tickets of this team.
    team_id: Option<Uuid>,
    /// Only tickets that this person works on.
    assignee_id: Option<Uuid>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists tickets, newest first.
#[utoipa::path(
    get,
    path = "/tickets",
    tag = "tickets",
    params(ListTicketsQuery),
    responses((status = 200, body = Page<Ticket>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_tickets(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListTicketsQuery>,
) -> ApiResult<Json<Page<Ticket>>> {
    let filter = TicketFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        is_resolved: query.is_resolved,
        status_id: query.status_id,
        type_id: query.type_id,
        priority_id: query.priority_id,
        team_id: query.team_id,
        assignee_id: query.assignee_id,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        tickets::list_tickets(&state.ctx, &actor, filter, page).await?,
    ))
}
