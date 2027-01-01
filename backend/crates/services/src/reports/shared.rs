//! Collecting the entries of a report.

use domain::{
    isp_payments::list_dues,
    reports::{DateBasis, ReportEntry, ReportFilter},
    shared::{DomainError, add_days},
};
use sqlx::PgConnection;

use crate::{ServiceResult, shared::company_day};

/// Most entries of one report, so that one request cannot fill the memory.
const MAX_ENTRIES: usize = 50_000;

/// Loads every entry of a report, newest first. What ISPs still have to be paid is
/// part of it, because it is a cost even if nobody paid it yet.
///
/// Without a last day, nothing that falls due in the future is added.
pub(super) async fn load_entries(
    conn: &mut PgConnection,
    filter: &ReportFilter,
) -> ServiceResult<Vec<ReportEntry>> {
    if filter
        .from
        .zip(filter.to)
        .is_some_and(|(from, to)| from > to)
    {
        return Err(DomainError::field("to", "The last day cannot be before the first.").into());
    }
    let limit = i64::try_from(MAX_ENTRIES + 1).unwrap_or(i64::MAX);
    let mut entries = db::report_entries::list(conn, filter, limit).await?;
    if filter.basis != DateBasis::Paid {
        let today = company_day(conn).await?.today;
        let until = match (filter.basis, filter.to) {
            (DateBasis::Due, Some(to)) => to.min(add_days(today, 400)),
            _ => today,
        };
        let costs = db::isp_costs::list(conn, None).await?;
        let categories = db::tax_categories::list(conn).await?;
        entries.extend(
            list_dues(&costs, &categories, today, until)
                .into_iter()
                .map(ReportEntry::from)
                .filter(|entry| filter.matches(entry)),
        );
        // Keeps the order of entries of the same day.
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.day(filter.basis)));
    }
    if entries.len() > MAX_ENTRIES {
        return Err(DomainError::Conflict(format!(
            "This report has more than {MAX_ENTRIES} entries. Choose fewer days or one project."
        ))
        .into());
    }
    Ok(entries)
}
