//! Listing targets.

use domain::{
    access::{Actor, catalogue::tickets},
    ticket_targets::TicketTarget,
};

use crate::{AppContext, ServiceResult};

/// Lists every target.
pub async fn list_ticket_targets(
    ctx: &AppContext,
    actor: &Actor,
) -> ServiceResult<Vec<TicketTarget>> {
    actor.require(tickets::CONFIGURE)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::ticket_targets::list(&mut conn).await?)
}
