//! Showing what is behind the sums of a report.

use domain::{
    access::{Actor, catalogue::reports},
    reports::{ReportEntry, ReportFilter},
    shared::{Page, PageRequest},
};

use super::shared::load_entries;
use crate::{AppContext, ServiceResult};

/// Lists the entries of a report, newest first.
pub async fn list_report_entries(
    ctx: &AppContext,
    actor: &Actor,
    filter: &ReportFilter,
    page: PageRequest,
) -> ServiceResult<Page<ReportEntry>> {
    actor.require_staff()?;
    actor.require(reports::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let entries = load_entries(&mut conn, filter).await?;
    let total = i64::try_from(entries.len()).unwrap_or(i64::MAX);
    let items = entries
        .into_iter()
        .skip(usize::try_from(page.offset()).unwrap_or(usize::MAX))
        .take(page.page_size as usize)
        .collect();
    Ok(Page::new(items, total, page))
}
