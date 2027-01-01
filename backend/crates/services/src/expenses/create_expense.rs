//! Adding an expense.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    expenses::{Expense, ExpenseInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::check_input;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds something that was spent.
pub async fn create_expense(
    ctx: &AppContext,
    actor: &Actor,
    input: ExpenseInput,
) -> ServiceResult<Expense> {
    actor.require_staff()?;
    actor.require(input.kind.create())?;
    let mut tx = ctx.pool.begin().await?;
    let input = check_input(&mut tx, actor, input).await?;
    let id = Uuid::now_v7();
    db::expenses::insert(&mut tx, id, &input, actor.user_id).await?;
    let created = db::expenses::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The expense"))?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Expense, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
