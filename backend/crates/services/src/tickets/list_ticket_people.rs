//! Listing everyone who can work on tickets.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::TicketCandidate,
};

use crate::{AppContext, ServiceResult};

/// Lists all staff who see tickets, for filters and the board. Who can get one
/// certain ticket is a narrower question, see
/// [`list_ticket_candidates`](super::list_ticket_candidates).
pub async fn list_ticket_people(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<Vec<TicketCandidate>> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::ticket_assignees::list_candidates(&mut conn, None).await?)
}
