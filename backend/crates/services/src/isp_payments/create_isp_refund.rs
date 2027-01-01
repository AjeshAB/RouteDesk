//! Asking an ISP for money back.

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

/// Adds a refund for one line of a payment.
pub async fn create_isp_refund(
    ctx: &AppContext,
    actor: &Actor,
    payment_id: Uuid,
    line_id: Uuid,
    input: IspRefundInput,
) -> ServiceResult<IspRefund> {
    actor.require_staff()?;
    actor.require(isp_payments::REFUND)?;
    let mut tx = ctx.pool.begin().await?;
    let payment = load_paid_locked(&mut tx, payment_id).await?;
    if !payment.lines.iter().any(|line| line.id == line_id) {
        return Err(DomainError::field("line_id", "Choose one of the options.").into());
    }
    let today = company_day(&mut tx).await?.today;
    let input = input.checked(open_for_refund(&payment, line_id, None), today)?;
    let id = Uuid::now_v7();
    db::isp_refunds::insert(&mut tx, id, line_id, &input).await?;
    let created = db::isp_refunds::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The refund"))?;
    record_change(
        &mut tx,
        actor,
        (EntityType::IspPayment, payment_id),
        ChangeAction::Updated,
        Changes::between(None, Some(&created.details)).labelled("Refund"),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
