//! Adding up expenses.

use domain::{
    access::Actor,
    expenses::{ExpenseFilter, ExpenseSummary},
};

use crate::{AppContext, ServiceResult, shared::company_day};

/// Adds up the expenses that [`list_expenses`](super::list_expenses) shows, and
/// those of this month, the last one and the financial year.
pub async fn summarise_expenses(
    ctx: &AppContext,
    actor: &Actor,
    filter: &ExpenseFilter,
) -> ServiceResult<ExpenseSummary> {
    actor.require_staff()?;
    actor.require(filter.kind.view())?;
    let mut conn = ctx.pool.acquire().await?;
    let day = company_day(&mut conn).await?;
    Ok(db::expenses::summarise(&mut conn, filter, day.today, day.year_start()).await?)
}
