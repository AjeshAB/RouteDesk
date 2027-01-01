//! Removing a payment that was entered by mistake.

use domain::{
    access::{Actor, catalogue::customer_invoices},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_invoice_locked;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a payment. The history of the invoice keeps what it was.
pub async fn delete_payment(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(customer_invoices::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let payment = db::payments::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The payment"))?;
    load_invoice_locked(&mut tx, actor, payment.invoice_id).await?;
    db::payments::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Invoice, payment.invoice_id),
        ChangeAction::Updated,
        Changes::between(Some(&payment.details), None).labelled("Payment"),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
