//! Listing saved views.

use domain::{
    access::{Actor, catalogue::tickets},
    tickets::TicketView,
};

use crate::{AppContext, ServiceResult};

/// Lists the shared views and the person's own. The first one is what the ticket
/// page opens with.
pub async fn list_ticket_views(ctx: &AppContext, actor: &Actor) -> ServiceResult<Vec<TicketView>> {
    actor.require_staff()?;
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    Ok(db::ticket_views::list(&mut conn, actor.user_id).await?)
}
