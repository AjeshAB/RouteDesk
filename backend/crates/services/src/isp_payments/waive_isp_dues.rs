//! Noting that something needs no payment.

use std::collections::BTreeMap;

use domain::{
    access::{Actor, catalogue::isp_payments},
    change_log::{ChangeAction, Changes, EntityType},
    isp_payments::{IspPaymentLineInput, IspWaiverInput},
};
use uuid::Uuid;

use super::shared::{explain_settled, load_costs, load_payment, settle};
use crate::{
    AppContext, ServiceResult,
    shared::{company_day, record_change},
};

/// Takes periods off the list of what is due, such as free months or what was paid
/// before RouteDesk was used. They can belong to several ISPs, each of which gets a
/// record of its own. Returns how many those are.
pub async fn waive_isp_dues(
    ctx: &AppContext,
    actor: &Actor,
    input: IspWaiverInput,
) -> ServiceResult<usize> {
    actor.require_staff()?;
    actor.require(isp_payments::CREATE)?;
    let input = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    let day = company_day(&mut tx).await?.today;
    let costs = load_costs(&mut tx, input.periods.iter().copied()).await?;
    let mut groups: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for period in input.periods {
        let cost = &costs[&period.charge_id];
        let isp_id = cost.isp.as_ref().map(|isp| isp.id);
        let currency = cost.charge.details.currency.as_str();
        let settled = settle(cost, period);
        groups.entry((isp_id, currency)).or_default().push(settled);
    }
    for ((isp_id, currency), periods) in &groups {
        let id = Uuid::now_v7();
        let new = db::isp_payments::NewWaiver {
            id,
            isp_id: *isp_id,
            currency,
            reason: &input.reason,
            day,
            created_by: actor.user_id,
        };
        db::isp_payments::insert_waiver(&mut tx, new).await?;
        for (position, (period, due_on)) in (1..).zip(periods) {
            let line = IspPaymentLineInput {
                period: *period,
                net: 0,
                tax: 0,
            };
            db::isp_payment_lines::insert(&mut tx, id, position, *due_on, &line)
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
    }
    tx.commit().await?;
    Ok(groups.len())
}
