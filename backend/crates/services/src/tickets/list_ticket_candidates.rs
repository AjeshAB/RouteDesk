//! Listing who can be assigned to a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::TicketCandidate,
};
use uuid::Uuid;

use super::shared::load_ticket;
use crate::{AppContext, ServiceResult};

/// Lists the people who can work on a ticket, with how many they have: those of
/// its team, or all staff who see tickets if it has none.
pub async fn list_ticket_candidates(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Vec<TicketCandidate>> {
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let ticket = load_ticket(&mut conn, actor, id).await?;
    Ok(db::ticket_assignees::list_candidates(&mut conn, ticket.team_id).await?)
}
