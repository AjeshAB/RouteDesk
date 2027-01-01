//! Removing a location.

use domain::{
    access::{Actor, catalogue::locations},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_location;
use crate::{
    AppContext, ServiceResult,
    shared::{explain_constraints, record_change},
};

/// Removes a location without links.
pub async fn delete_location(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(locations::DELETE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_location(&mut tx, actor, id).await?;
    db::locations::delete(&mut tx, id).await.map_err(|error| {
        explain_constraints(
            error,
[("links_location_fkey",
            DomainError::Conflict(
                "This location still has links. Remove them first, or close the location instead."
                    .to_owned(),
            ),),
("invoice_lines_charge_fkey", DomainError::Conflict("This location is on an invoice. Close it instead, which keeps its records.".to_owned())),("isp_payment_lines_charge_fkey", DomainError::Conflict("An ISP payment was recorded for this location. Close it instead, which keeps its records.".to_owned())),("expenses_location_fkey", DomainError::Conflict("This location has expenses. Close it instead, which keeps its records.".to_owned())),("tickets_location_fkey", DomainError::Conflict("This location has tickets. Close it instead, which keeps its records.".to_owned())),],)
    })?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Location, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
