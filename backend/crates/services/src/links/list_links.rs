//! Listing links.

use domain::{
    access::{Actor, catalogue::links},
    fields::RecordKind,
    links::{Link, LinkFilter},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult, shared::hide_from_customer};

/// Lists links that match the filter, one page at a time.
///
/// Customers only get those of their own projects, without internal details.
pub async fn list_links(
    ctx: &AppContext,
    actor: &Actor,
    filter: LinkFilter,
    page: PageRequest,
) -> ServiceResult<Page<Link>> {
    actor.require(links::VIEW)?;
    let filter = LinkFilter {
        visible_to: actor.limited_to(),
        ..filter
    };
    let mut conn = ctx.pool.acquire().await?;
    let (mut links, total) = db::links::list(&mut conn, &filter, page).await?;
    let details = links.iter_mut().map(|link| &mut link.details);
    hide_from_customer(&mut conn, actor, RecordKind::Link, details).await?;
    Ok(Page::new(links, total, page))
}
