//! Downloading a report.

use domain::{
    access::{Actor, catalogue::reports},
    reports::{ReportFilter, ReportGrouping, group_entries},
};

use super::shared::load_entries;
use crate::{AppContext, ServiceResult};

/// Draws a spreadsheet with the sums on one sheet and every entry on another.
pub async fn export_report(
    ctx: &AppContext,
    actor: &Actor,
    filter: &ReportFilter,
    grouping: ReportGrouping,
) -> ServiceResult<Vec<u8>> {
    actor.require_staff()?;
    actor.require(reports::EXPORT)?;
    let mut conn = ctx.pool.acquire().await?;
    let entries = load_entries(&mut conn, filter).await?;
    let groups = group_entries(&entries, grouping, filter.basis);
    Ok(documents::finance_report(grouping, &groups, &entries)?)
}
