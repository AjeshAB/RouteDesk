//! Putting tickets into groups, for the board and for lists with headings.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::{DomainError, PageRequest},
    tickets::{TicketGroup, TicketQuery},
};

use super::search_scope::{load_ticket_fields, load_viewer};
use crate::{AppContext, ServiceResult};

/// How tickets are put into groups.
pub struct TicketGrouping {
    /// Which tickets.
    pub query: TicketQuery,
    /// Key of the field that they are grouped by.
    pub group_by: String,
    /// How many tickets of each group to load.
    pub per_group: Option<u32>,
    /// Leaves out what was done more than so many days ago.
    pub done_within_days: Option<u16>,
    /// Minutes that the reader's clock is ahead of UTC.
    pub utc_offset_minutes: i32,
}

/// Counts the tickets of each group and loads the first of them. Groups without
/// tickets are left out.
pub async fn group_tickets(
    ctx: &AppContext,
    actor: &Actor,
    grouping: TicketGrouping,
) -> ServiceResult<Vec<TicketGroup>> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let fields = load_ticket_fields(&mut conn).await?;
    let viewer = load_viewer(&mut conn, actor, grouping.utc_offset_minutes).await?;
    let filter = grouping
        .query
        .resolve(&fields, &viewer)?
        .done_within(grouping.done_within_days, &viewer);
    let field = fields
        .find(&grouping.group_by)
        .filter(|field| field.can_group)
        .ok_or_else(|| {
            DomainError::field("group_by", "Tickets cannot be grouped by this field.")
        })?;
    let per_group = PageRequest::new(None, grouping.per_group).limit();
    Ok(db::ticket_search::list_groups(&mut conn, &filter, field, per_group).await?)
}
