//! Removing a refund that was entered by mistake.

use domain::{
    access::{Actor, catalogue::isp_payments},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a refund. The history of the payment keeps what it was.
pub async fn delete_isp_refund(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require_staff()?;
    actor.require(isp_payments::REFUND)?;
    let mut tx = ctx.pool.begin().await?;
    let before = db::isp_refunds::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The refund"))?;
    db::isp_refunds::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::IspPayment, before.payment_id),
        ChangeAction::Updated,
        Changes::between(Some(&before.details), None).labelled("Refund"),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
