//! Removing a link.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_link;
use crate::{
    AppContext, ServiceResult,
    shared::{explain_constraints, record_change},
};

/// Removes a link that was entered by mistake, with its equipment, logins and
/// contacts. A link that has ended should be terminated instead, which keeps its
/// records.
pub async fn delete_link(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(links::DELETE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_link(&mut tx, actor, id).await?;
    db::links::delete(&mut tx, id).await.map_err(|error| {
        explain_constraints(
            error,
            [("invoice_lines_charge_fkey",
            DomainError::Conflict(
                "This link is on an invoice. Terminate it instead, which keeps its records."
                    .to_owned(),
            )),("isp_payment_lines_charge_fkey", DomainError::Conflict("An ISP payment was recorded for this link. Terminate it instead, which keeps its records.".to_owned())),("tickets_link_fkey", DomainError::Conflict("This link has tickets. Terminate it instead, which keeps its records.".to_owned())),],
        )
    })?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
