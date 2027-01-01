//! Recording a payment to an ISP.

use domain::{
    access::{Actor, catalogue::isp_payments},
    change_log::{ChangeAction, Changes, EntityType},
    isp_payments::{IspPaymentDetails, IspPaymentInput, IspPaymentLineInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{explain_settled, load_costs, load_payment, settle};
use crate::{
    AppContext, ServiceResult,
    isps::load_isp,
    shared::{company_day, record_change},
};

/// Records what was paid on one bill. It can cover several links of the ISP.
pub async fn create_isp_payment(
    ctx: &AppContext,
    actor: &Actor,
    input: IspPaymentInput,
) -> ServiceResult<IspPaymentDetails> {
    actor.require_staff()?;
    actor.require(isp_payments::CREATE)?;
    let mut tx = ctx.pool.begin().await?;
    let today = company_day(&mut tx).await?.today;
    let input = input.checked(today)?;
    load_isp(&mut tx, input.isp_id).await?;
    let costs = load_costs(&mut tx, input.lines.iter().map(|line| line.period)).await?;
    // Costs of a whole location or project name no ISP, so they fit any.
    if costs
        .values()
        .any(|cost| cost.isp.as_ref().is_some_and(|isp| isp.id != input.isp_id))
    {
        return Err(DomainError::field(
            "isp_id",
            "Some of these links belong to another ISP. Record a payment for each ISP.",
        )
        .into());
    }
    let mut currencies = costs.values().map(|cost| &cost.charge.details.currency);
    let currency = currencies.next().cloned().unwrap_or_default();
    if currencies.any(|other| *other != currency) {
        return Err(DomainError::field(
            "lines",
            "These have different currencies. Record a payment for each currency.",
        )
        .into());
    }

    let id = Uuid::now_v7();
    db::isp_payments::insert(&mut tx, id, &currency, &input, actor.user_id).await?;
    for (position, line) in (1..).zip(&input.lines) {
        let cost = &costs[&line.period.charge_id];
        let (period, due_on) = settle(cost, line.period);
        let line = IspPaymentLineInput {
            period,
            ..line.clone()
        };
        db::isp_payment_lines::insert(&mut tx, id, position, due_on, &line)
            .await
            .map_err(explain_settled)?;
    }
    let created = load_payment(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::IspPayment, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created.payment)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
