//! Comparing links.

use chrono::Utc;
use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::{AnalyticsRange, LinkReportRow, MonitorFilter, ReportSort},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

/// Lists all links that were checked in a range with their figures, the worst
/// first. Customers only get those of their own projects.
pub async fn list_uptime_report(
    ctx: &AppContext,
    actor: &Actor,
    range: AnalyticsRange,
    sort: ReportSort,
    filter: MonitorFilter,
    page: PageRequest,
) -> ServiceResult<Page<LinkReportRow>> {
    actor.require(monitoring::VIEW)?;
    let filter = MonitorFilter {
        visible_to: actor.limited_to(),
        ..filter
    };
    let from = range.start(Utc::now());
    let mut conn = ctx.pool.acquire().await?;
    let (links, total) = db::link_report::list(&mut conn, from, sort, &filter, page).await?;
    Ok(Page::new(links, total, page))
}
