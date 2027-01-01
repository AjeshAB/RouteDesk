//! Searching tickets.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::{Page, PageRequest},
    tickets::{Ticket, TicketPlace, TicketQuery},
};

use super::search_scope::{load_ticket_fields, load_viewer};
use crate::{AppContext, ServiceResult};

/// Lists tickets that match, one page at a time. Staff see all of them, because
/// work passes between the teams. `place` limits the list to one record.
pub async fn search_tickets(
    ctx: &AppContext,
    actor: &Actor,
    query: &TicketQuery,
    place: TicketPlace,
    utc_offset_minutes: i32,
    page: PageRequest,
) -> ServiceResult<Page<Ticket>> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let fields = load_ticket_fields(&mut conn).await?;
    let viewer = load_viewer(&mut conn, actor, utc_offset_minutes).await?;
    let filter = query.resolve(&fields, &viewer)?.about(place);
    let (tickets, total) = db::ticket_search::list(&mut conn, &filter, page).await?;
    Ok(Page::new(tickets, total, page))
}
