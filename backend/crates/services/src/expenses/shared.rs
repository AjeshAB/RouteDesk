//! Helpers for the services of expenses.

use domain::{
    access::{Actor, Permission},
    expenses::{Expense, ExpenseInput, ExpenseKind},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult,
    locations::load_location,
    shared::{company_day, load_choice},
};

/// Loads an expense, if the person holds the permission for its kind. An expense of
/// a kind that they cannot even see counts as missing.
pub(crate) async fn load_expense(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
    permission: fn(ExpenseKind) -> Permission,
) -> ServiceResult<Expense> {
    actor.require_staff()?;
    actor.require_any(&ExpenseKind::ALL.map(permission))?;
    let expense = db::expenses::find(conn, id)
        .await?
        .filter(|expense| actor.require(expense.details.kind.view()).is_ok())
        .ok_or(DomainError::NotFound("The expense"))?;
    actor.require(permission(expense.details.kind))?;
    Ok(expense)
}

/// Cleans and checks input, including its choices.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    actor: &Actor,
    input: ExpenseInput,
) -> ServiceResult<ExpenseInput> {
    let today = company_day(conn).await?.today;
    let input = input.checked(today)?;
    load_choice(conn, "type_id", input.kind.types(), Some(input.type_id)).await?;
    if let Some(id) = input.location_id {
        load_location(conn, actor, id).await?;
    }
    Ok(input)
}
