//! Following up on a refund.

use domain::{
    access::{Actor, catalogue::isp_payments},
    change_log::{ChangeAction, Changes, EntityType},
    isp_payments::{IspRefund, IspRefundInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{load_paid_locked, open_for_refund};
use crate::{
    AppContext, ServiceResult,
    shared::{company_day, record_change},
};

/// Stores a changed refund, such as one that arrived.
pub async fn update_isp_refund(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: IspRefundInput,
) -> ServiceResult<IspRefund> {
    actor.require_staff()?;
    actor.require(isp_payments::REFUND)?;
    let missing = DomainError::NotFound("The refund");
    let mut tx = ctx.pool.begin().await?;
    let before = db::isp_refunds::find(&mut tx, id)
        .await?
        .ok_or(missing.clone())?;
    let payment = load_paid_locked(&mut tx, before.payment_id).await?;
    let today = company_day(&mut tx).await?.today;
    let input = input.checked(open_for_refund(&payment, before.line_id, Some(id)), today)?;
    db::isp_refunds::update(&mut tx, id, &input).await?;
    let after = db::isp_refunds::find(&mut tx, id).await?.ok_or(missing)?;
    record_change(
        &mut tx,
        actor,
        (EntityType::IspPayment, before.payment_id),
        ChangeAction::Updated,
        Changes::between(Some(&before.details), Some(&after.details)).labelled("Refund"),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
