//! Opening an expense.

use domain::{
    access::Actor,
    expenses::{Expense, ExpenseKind},
};
use uuid::Uuid;

use super::shared::load_expense;
use crate::{AppContext, ServiceResult};

/// Loads one expense.
pub async fn get_expense(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<Expense> {
    let mut conn = ctx.pool.acquire().await?;
    load_expense(&mut conn, actor, id, ExpenseKind::view).await
}
