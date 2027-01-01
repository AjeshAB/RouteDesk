//! Reading the ping log of a link.

use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::LinkCheck,
    shared::{Page, PageRequest},
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, links::load_link};

/// Lists the checks of a link with every ping, newest first.
pub async fn list_link_checks(
    ctx: &AppContext,
    actor: &Actor,
    link_id: Uuid,
    only_losses: bool,
    page: PageRequest,
) -> ServiceResult<Page<LinkCheck>> {
    actor.require(monitoring::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_link(&mut conn, actor, link_id).await?;
    let (checks, total) = db::link_checks::list(&mut conn, link_id, only_losses, page).await?;
    Ok(Page::new(checks, total, page))
}
