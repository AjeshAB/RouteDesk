//! Taking back a payment that did not count.

use domain::{
    access::{Actor, catalogue::isp_payments},
    change_log::{ChangeAction, Changes, EntityType},
    isp_payments::{IspPaymentDetails, IspPaymentStatus, IspRefundStatus, IspRejectionInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_payment;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Notes that a payment failed, or was entered by mistake. What it was for is due
/// again. The same goes for a decision that there was nothing to pay.
pub async fn reject_isp_payment(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: IspRejectionInput,
) -> ServiceResult<IspPaymentDetails> {
    actor.require_staff()?;
    actor.require(isp_payments::REJECT)?;
    let input = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    db::isp_payments::lock(&mut tx, id).await?;
    let before = load_payment(&mut tx, id).await?;
    if before.payment.status == IspPaymentStatus::Rejected {
        return Err(DomainError::Conflict("This was rejected already.".to_owned()).into());
    }
    if before
        .refunds
        .iter()
        .any(|refund| refund.details.status != IspRefundStatus::Refused)
    {
        return Err(DomainError::Conflict(
            "A refund was asked for this payment, so it must have arrived. Remove the refund first."
                .to_owned(),
        )
        .into());
    }
    db::isp_payments::reject(&mut tx, id, &input.reason).await?;
    db::isp_payment_lines::release(&mut tx, id).await?;
    let after = load_payment(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::IspPayment, id),
        ChangeAction::Updated,
        Changes::between(Some(&before.payment), Some(&after.payment)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
