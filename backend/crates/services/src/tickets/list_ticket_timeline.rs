//! Reading the timeline of a ticket.

use domain::{
    access::{Actor, catalogue::tickets},
    shared::{Page, PageRequest},
    tickets::TimelineItem,
};
use uuid::Uuid;

use super::shared::load_ticket;
use crate::{AppContext, ServiceResult};

/// Lists what people wrote about a ticket and what changed, newest first.
pub async fn list_ticket_timeline(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    page: PageRequest,
) -> ServiceResult<Page<TimelineItem>> {
    actor.require(tickets::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_ticket(&mut conn, actor, id).await?;
    let (items, total) = db::ticket_entries::list_timeline(&mut conn, id, page).await?;
    Ok(Page::new(items, total, page))
}
