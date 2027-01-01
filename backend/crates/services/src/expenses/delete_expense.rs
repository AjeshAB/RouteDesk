//! Removing an expense.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    expenses::ExpenseKind,
};
use uuid::Uuid;

use super::shared::load_expense;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes an expense that was entered by mistake, with its files.
pub async fn delete_expense(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    let mut tx = ctx.pool.begin().await?;
    let before = load_expense(&mut tx, actor, id, ExpenseKind::delete).await?;
    db::expenses::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Expense, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
