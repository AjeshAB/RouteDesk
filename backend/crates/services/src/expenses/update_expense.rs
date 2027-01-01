//! Changing an expense.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    expenses::{Expense, ExpenseInput, ExpenseKind},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{check_input, load_expense};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores a changed expense.
pub async fn update_expense(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: ExpenseInput,
) -> ServiceResult<Expense> {
    let mut tx = ctx.pool.begin().await?;
    let before = load_expense(&mut tx, actor, id, ExpenseKind::edit).await?;
    if input.kind != before.details.kind {
        return Err(DomainError::field(
            "kind",
            "This cannot be changed. Add another expense instead.",
        )
        .into());
    }
    let input = check_input(&mut tx, actor, input).await?;
    db::expenses::update(&mut tx, id, &input).await?;
    let after = load_expense(&mut tx, actor, id, ExpenseKind::edit).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Expense, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
