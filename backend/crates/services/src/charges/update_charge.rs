//! Changing a price.

use domain::{
    access::{Actor, catalogue::charges},
    change_log::{ChangeAction, Changes},
    charges::{Charge, ChargeInput, ChargeSide, CycleUnit},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{check_input, history_of, label_of, load_charge, load_editable_charge};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores a changed charge. Invoices that exist keep the old price, and the next
/// one uses the new.
pub async fn update_charge(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: ChargeInput,
) -> ServiceResult<Charge> {
    actor.require_any(&[charges::EDIT, charges::EDIT_COSTS])?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_editable_charge(&mut tx, actor, id).await?;
    let input = check_input(&mut tx, input).await?;
    require_change_fits(&before, &input)?;
    db::charges::update(&mut tx, id, &input).await?;
    let after = load_charge(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        history_of(before.owner, before.details.side),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)).labelled(label_of(&before)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}

/// Refuses changes that would contradict invoices or payments that exist.
fn require_change_fits(before: &Charge, input: &ChargeInput) -> Result<(), DomainError> {
    let old = &before.details;
    if input.side != old.side {
        return Err(DomainError::field(
            "side",
            "This cannot be changed. Add a new charge instead.",
        ));
    }
    if before.billed_until.is_none() {
        return Ok(());
    }
    let is_cost = old.side == ChargeSide::Isp;
    if old.cycle.unit == CycleUnit::Once {
        let message = if is_cost {
            "This was paid already. Reject the payment first, or add another charge."
        } else {
            "This was invoiced already. Take it back with a credit note, or add another charge."
        };
        return Err(DomainError::Conflict(message.to_owned()));
    }
    if input.cycle.unit == CycleUnit::Once || input.starts_on != old.starts_on {
        return Err(DomainError::field(
            "starts_on",
            if is_cost {
                "This was paid already, so its start stays. End it and add another charge instead."
            } else {
                "This was invoiced already, so its start stays. End it and add another charge instead."
            },
        ));
    }
    Ok(())
}
