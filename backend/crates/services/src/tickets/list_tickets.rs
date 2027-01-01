//! Listing tickets.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::{Page, PageRequest},
    tickets::{Ticket, TicketFilter},
};

use crate::{AppContext, ServiceResult};

/// Lists tickets that match the filter, one page at a time. Staff see all of
/// them, because work passes between the teams.
pub async fn list_tickets(
    ctx: &AppContext,
    actor: &Actor,
    filter: TicketFilter,
    page: PageRequest,
) -> ServiceResult<Page<Ticket>> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let (tickets, total) = db::tickets::list(&mut conn, &filter, page).await?;
    Ok(Page::new(tickets, total, page))
}
