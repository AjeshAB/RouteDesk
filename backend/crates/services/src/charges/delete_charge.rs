//! Removing a price.

use domain::{
    access::{Actor, catalogue::charges},
    change_log::{ChangeAction, Changes},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{history_of, label_of, load_editable_charge};
use crate::{
    AppContext, ServiceResult,
    shared::{explain_constraints, record_change},
};

/// Removes a charge that was never invoiced.
pub async fn delete_charge(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require_any(&[charges::EDIT, charges::EDIT_COSTS])?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_editable_charge(&mut tx, actor, id).await?;
    db::charges::delete(&mut tx, id).await.map_err(|error| {
        explain_constraints(
            error,
            [
                (
                    "invoice_lines_charge_fkey",
                    DomainError::Conflict(
                        "This charge is on an invoice. Give it a last day instead.".to_owned(),
                    ),
                ),
                (
                    "isp_payment_lines_charge_fkey",
                    DomainError::Conflict(
                        "An ISP payment was recorded for this charge. Give it a last day instead."
                            .to_owned(),
                    ),
                ),
            ],
        )
    })?;
    record_change(
        &mut tx,
        actor,
        history_of(before.owner, before.details.side),
        ChangeAction::Updated,
        Changes::between(Some(&before), None).labelled(label_of(&before)),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
