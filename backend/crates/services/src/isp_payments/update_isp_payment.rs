//! Correcting a payment to an ISP.

use domain::{
    access::{Actor, catalogue::isp_payments},
    change_log::{ChangeAction, Changes, EntityType},
    isp_payments::{IspPaymentDetails, IspPaymentInput, IspPaymentLineInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{
    explain_settled, load_costs, load_paid_locked, load_payment, open_for_refund, settle,
};
use crate::{
    AppContext, ServiceResult,
    shared::{company_day, record_change},
};

/// Stores a corrected payment. The ISP and the charges stay, because another
/// payment would be meant otherwise.
pub async fn update_isp_payment(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: IspPaymentInput,
) -> ServiceResult<IspPaymentDetails> {
    actor.require_staff()?;
    actor.require(isp_payments::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let today = company_day(&mut tx).await?.today;
    let input = input.checked(today)?;
    let before = load_paid_locked(&mut tx, id).await?;
    let charges = before
        .lines
        .iter()
        .map(|line| line.details.period.charge_id);
    let is_same = before.payment.isp_id == Some(input.isp_id)
        && charges.eq(input.lines.iter().map(|line| line.period.charge_id));
    if !is_same {
        return Err(DomainError::Conflict(
            "What was paid and to whom cannot be changed. Reject this payment and record another."
                .to_owned(),
        )
        .into());
    }

    db::isp_payments::update(&mut tx, id, &input).await?;
    let costs = load_costs(&mut tx, input.lines.iter().map(|line| line.period)).await?;
    // Otherwise two lines of this payment could be in each other's way.
    db::isp_payment_lines::release(&mut tx, id).await?;
    for (index, (old, new)) in before.lines.iter().zip(&input.lines).enumerate() {
        let asked_back = old.details.net + old.details.tax - open_for_refund(&before, old.id, None);
        if new.net + new.tax < asked_back {
            return Err(DomainError::Validation(
                [(
                    format!("lines.{index}.net").into(),
                    "This is less than what was asked back for it.".to_owned(),
                )]
                .into(),
            )
            .into());
        }
        let (period, due_on) = settle(&costs[&new.period.charge_id], new.period);
        let line = IspPaymentLineInput {
            period,
            ..new.clone()
        };
        db::isp_payment_lines::update(&mut tx, old.id, due_on, &line)
            .await
            .map_err(explain_settled)?;
    }

    let after = load_payment(&mut tx, id).await?;
    let mut changes = Changes::between(Some(&before.payment), Some(&after.payment));
    for (old, new) in before.lines.iter().zip(&after.lines) {
        let label = format!("{}, {}", new.description, new.place);
        changes = changes.and(Changes::between(Some(old), Some(new)).labelled(&label));
    }
    record_change(
        &mut tx,
        actor,
        (EntityType::IspPayment, id),
        ChangeAction::Updated,
        changes,
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
