//! Listing expenses.

use domain::{
    access::Actor,
    expenses::{Expense, ExpenseFilter},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

/// Lists expenses of one kind, newest first.
pub async fn list_expenses(
    ctx: &AppContext,
    actor: &Actor,
    filter: &ExpenseFilter,
    page: PageRequest,
) -> ServiceResult<Page<Expense>> {
    actor.require_staff()?;
    actor.require(filter.kind.view())?;
    let mut conn = ctx.pool.acquire().await?;
    let (expenses, total) = db::expenses::list(&mut conn, filter, page).await?;
    Ok(Page::new(expenses, total, page))
}
