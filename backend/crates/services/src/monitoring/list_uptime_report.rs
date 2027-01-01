//! Comparing links.

use chrono::Utc;
use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::{AnalyticsRange, LinkReportRow, ReportSort},
    shared::{Page, PageRequest},
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult};

/// Lists all links that were checked in a range with their figures, the worst
/// first. Customers only get those of their own projects.
pub async fn list_uptime_report(
    ctx: &AppContext,
    actor: &Actor,
    range: AnalyticsRange,
    sort: ReportSort,
    project_id: Option<Uuid>,
    page: PageRequest,
) -> ServiceResult<Page<LinkReportRow>> {
    actor.require(monitoring::VIEW)?;
    let from = range.start(Utc::now());
    let mut conn = ctx.pool.acquire().await?;
    let (links, total) =
        db::link_report::list(&mut conn, from, sort, project_id, actor.limited_to(), page).await?;
    Ok(Page::new(links, total, page))
}
