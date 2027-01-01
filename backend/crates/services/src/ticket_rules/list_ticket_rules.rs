//! Listing rules.

use domain::{
    access::{Actor, catalogue::tickets},
    ticket_rules::TicketRule,
};

use crate::{AppContext, ServiceResult};

/// Lists every rule, in the order in which they act.
pub async fn list_ticket_rules(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<TicketRule>> {
    actor.require(tickets::CONFIGURE)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::ticket_rules::list(&mut conn).await?)
}
