//! Giving a ticket the most urgent priority.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::DomainError,
    tickets::{Ticket, top_priority},
};
use uuid::Uuid;

use super::{shared::load_ticket, update_ticket::revise_ticket};
use crate::{AppContext, ServiceResult, ticket_settings::load_options};

/// Raises a ticket to the first active priority, as a change like any other,
/// so that its rules, clock and history follow. A ticket that has it already
/// stays as it is.
pub async fn boost_ticket(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Ticket> {
    actor.require(tickets::EDIT)?;
    let (ticket, top) = {
        let mut conn = ctx.pool.acquire().await?;
        let ticket = load_ticket(&mut conn, actor, id).await?;
        let options = load_options(&mut conn).await?;
        let top = top_priority(&options.priorities)
            .map(|priority| priority.id)
            .ok_or_else(|| {
                DomainError::Conflict(
                    "There is no active priority. Add one under Settings first.".to_owned(),
                )
            })?;
        (ticket, top)
    };
    if ticket.priority_id == top {
        return Ok(ticket);
    }
    revise_ticket(ctx, actor, id, |input| input.priority_id = top).await
}
