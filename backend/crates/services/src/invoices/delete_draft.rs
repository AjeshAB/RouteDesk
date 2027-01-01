//! Throwing a draft away.

use domain::{
    access::{Actor, catalogue::customer_invoices},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_invoice_locked;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a draft. What is on it is due again, so the next run makes a new one
/// with the prices of that moment.
pub async fn delete_draft(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(customer_invoices::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let draft = load_invoice_locked(&mut tx, actor, id).await?;
    if draft.invoice.number.is_some() {
        return Err(DomainError::Conflict(
            "An issued invoice has to stay. Take it back with a credit note instead.".to_owned(),
        )
        .into());
    }
    db::invoices::delete_draft(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Invoice, id),
        ChangeAction::Deleted,
        Changes::between(Some(&draft.invoice), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
