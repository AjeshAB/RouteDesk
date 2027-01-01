//! Listing the tags of tickets.

use domain::access::{Actor, catalogue::tickets};

use crate::{AppContext, ServiceResult};

/// Lists every tag that a ticket has, to choose from.
pub async fn list_ticket_tags(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<String>> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::tickets::list_tags(&mut conn).await?)
}
