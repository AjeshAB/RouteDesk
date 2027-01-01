//! `POST /api/tickets/groups`

use axum::{Json, extract::State};
use domain::tickets::{TicketGroup, TicketQuery};
use serde::Deserialize;
use services::tickets::{self, TicketGrouping};
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiJson, CurrentUser},
    state::AppState,
};

/// Which tickets to put into groups, and how.
#[derive(Deserialize, ToSchema)]
pub struct GroupTicketsRequest {
    /// Filters and order.
    query: TicketQuery,
    /// Key of the field that gives the groups.
    group_by: String,
    /// Tickets to load for each group, up to 100.
    per_group: Option<u32>,
    /// Leaves out what was done more than so many days ago.
    done_within_days: Option<u16>,
    /// Minutes that the reader's clock is ahead of UTC. Decides what "today" is.
    #[serde(default)]
    utc_offset_minutes: i32,
}

/// Counts the tickets of each group and lists the first of them.
#[utoipa::path(
    post,
    path = "/tickets/groups",
    tag = "tickets",
    request_body = GroupTicketsRequest,
    responses((status = 200, body = Vec<TicketGroup>), (status = "4XX", body = ErrorBody)),
)]
pub async fn group_tickets(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiJson(body): ApiJson<GroupTicketsRequest>,
) -> ApiResult<Json<Vec<TicketGroup>>> {
    let grouping = TicketGrouping {
        query: body.query,
        group_by: body.group_by,
        per_group: body.per_group,
        done_within_days: body.done_within_days,
        utc_offset_minutes: body.utc_offset_minutes,
    };
    Ok(Json(
        tickets::group_tickets(&state.ctx, &actor, grouping).await?,
    ))
}
