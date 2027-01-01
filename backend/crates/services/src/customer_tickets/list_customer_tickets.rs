//! Listing the tickets of a customer.

use domain::{
    access::{Actor, catalogue::tickets},
    fields::RecordKind,
    shared::{Page, PageRequest},
    tickets::CustomerTicket,
};

use super::CustomerTicketFilter;
use crate::{
    AppContext, ServiceResult,
    shared::{hide_from_customer, require_customer},
};

/// Lists the tickets that this customer sees, newest first.
pub async fn list_customer_tickets(
    ctx: &AppContext,
    actor: &Actor,
    filter: &CustomerTicketFilter,
    page: PageRequest,
) -> ServiceResult<Page<CustomerTicket>> {
    actor.require(tickets::VIEW)?;
    let user_id = require_customer(actor)?;
    let mut conn = ctx.pool.acquire().await?;
    let (mut items, total) = db::customer_tickets::list(&mut conn, user_id, filter, page).await?;
    let details = items.iter_mut().map(|ticket| &mut ticket.details);
    hide_from_customer(&mut conn, actor, RecordKind::Ticket, details).await?;
    Ok(Page::new(items, total, page))
}
