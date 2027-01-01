//! Listing links with their live status.

use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::{MonitorFilter, MonitoredLink},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

/// Lists links with their latest checks, those with problems first. Customers only
/// get those of their own projects.
pub async fn list_monitored_links(
    ctx: &AppContext,
    actor: &Actor,
    filter: MonitorFilter,
    page: PageRequest,
) -> ServiceResult<Page<MonitoredLink>> {
    actor.require(monitoring::VIEW)?;
    let filter = MonitorFilter {
        visible_to: actor.limited_to(),
        ..filter
    };
    let mut conn = ctx.pool.acquire().await?;
    let (links, total) = db::link_monitors::list(&mut conn, &filter, page).await?;
    Ok(Page::new(links, total, page))
}
