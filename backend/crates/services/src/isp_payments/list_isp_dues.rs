//! Listing what ISPs have to be paid.

use domain::{
    access::{Actor, catalogue::isp_payments},
    isp_payments::{IspDue, IspDueFilter, IspDueTotal, due_totals, list_dues},
    shared::{Page, PageRequest, add_days},
};

use crate::{AppContext, ServiceResult, shared::company_day};

/// What is due, and what it comes to.
#[derive(Debug)]
pub struct IspDueList {
    /// One page of it, the earliest first.
    pub page: Page<IspDue>,
    /// Sums over all pages.
    pub totals: Vec<IspDueTotal>,
}

/// Works out what has to be paid within `days` days, and what is late. With -1 only
/// what is late is listed.
pub async fn list_isp_dues(
    ctx: &AppContext,
    actor: &Actor,
    filter: &IspDueFilter,
    days: i64,
    page: PageRequest,
) -> ServiceResult<IspDueList> {
    actor.require_staff()?;
    actor.require(isp_payments::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let costs = db::isp_costs::list(&mut conn, None).await?;
    let categories = db::tax_categories::list(&mut conn).await?;
    let today = company_day(&mut conn).await?.today;
    let until = add_days(today, days.clamp(-1, 400));
    let mut dues = list_dues(&costs, &categories, today, until);
    dues.retain(|due| filter.matches(due));
    let totals = due_totals(&dues);
    let total = i64::try_from(dues.len()).unwrap_or(i64::MAX);
    let items = dues
        .into_iter()
        .skip(usize::try_from(page.offset()).unwrap_or(usize::MAX))
        .take(page.page_size as usize)
        .collect();
    Ok(IspDueList {
        page: Page::new(items, total, page),
        totals,
    })
}
