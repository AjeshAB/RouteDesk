//! Adding up income and costs.

use domain::{
    access::{Actor, catalogue::reports},
    reports::{ReportFilter, ReportGroup, ReportGrouping, ReportSums, group_entries, total_sums},
};

use super::shared::load_entries;
use crate::{AppContext, ServiceResult};

/// The sums of a report.
#[derive(Debug)]
pub struct ReportOverview {
    /// Everything, for each currency.
    pub totals: Vec<ReportSums>,
    /// The same split into groups.
    pub groups: Vec<ReportGroup>,
}

/// Adds up income and costs. Who may see reports sees all amounts in them, whatever
/// other permissions they have.
pub async fn get_report(
    ctx: &AppContext,
    actor: &Actor,
    filter: &ReportFilter,
    grouping: ReportGrouping,
) -> ServiceResult<ReportOverview> {
    actor.require_staff()?;
    actor.require(reports::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let entries = load_entries(&mut conn, filter).await?;
    Ok(ReportOverview {
        totals: total_sums(&entries),
        groups: group_entries(&entries, grouping, filter.basis),
    })
}
