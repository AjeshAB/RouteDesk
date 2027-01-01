//! Comparing projects, locations and providers.

use chrono::Utc;
use domain::{
    access::{Actor, catalogue::monitoring},
    monitoring::{AnalyticsRange, GroupBy, GroupSort, LinkGroup, MonitorFilter, MonitoringStatus},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

/// How to group links and what to show of the groups.
#[derive(Debug, Clone, Copy)]
pub struct Grouping {
    /// What belongs together.
    pub by: GroupBy,
    /// How far the figures look back.
    pub range: AnalyticsRange,
    /// Only groups that have a link with this status.
    pub status: Option<MonitoringStatus>,
    /// Which one comes first.
    pub sort: GroupSort,
}

/// Lists groups of links with what works now and the figures over a range.
/// Customers only get links of their own projects.
pub async fn list_link_groups(
    ctx: &AppContext,
    actor: &Actor,
    grouping: Grouping,
    filter: MonitorFilter,
    page: PageRequest,
) -> ServiceResult<Page<LinkGroup>> {
    actor.require(monitoring::VIEW)?;
    let filter = MonitorFilter {
        visible_to: actor.limited_to(),
        ..filter
    };
    let Grouping {
        by,
        range,
        status,
        sort,
    } = grouping;
    let from = range.start(Utc::now());
    let mut conn = ctx.pool.acquire().await?;
    let (groups, total) =
        db::link_groups::list(&mut conn, by, from, &filter, status, sort, page).await?;
    Ok(Page::new(groups, total, page))
}
