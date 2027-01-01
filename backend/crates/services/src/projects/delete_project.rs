//! Removing a project.

use domain::{
    access::{Actor, catalogue::projects},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_project;
use crate::{
    AppContext, ServiceResult,
    shared::{explain_constraints, record_change},
};

/// Removes a project that nothing depends on.
pub async fn delete_project(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(projects::DELETE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_project(&mut tx, actor, id).await?;
    db::projects::delete(&mut tx, id).await.map_err(|error| {
        explain_constraints(
            error,
[("locations_project_fkey",
            DomainError::Conflict(
                "This project still has locations. Remove them first, or close the project instead.".to_owned(),
            ),),
("invoices_billing_profile_fkey", DomainError::Conflict("This project is on an invoice. Close it instead, which keeps its records.".to_owned())),("isp_payment_lines_charge_fkey", DomainError::Conflict("An ISP payment was recorded for this project. Close it instead, which keeps its records.".to_owned())),("tickets_project_fkey", DomainError::Conflict("This project has tickets. Close it instead, which keeps its records.".to_owned())),],)
    })?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Project, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
