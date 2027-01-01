//! Removing a billing profile.

use domain::{
    access::{Actor, catalogue::projects},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_billing_profile;
use crate::{
    AppContext, ServiceResult,
    shared::{explain_constraints, record_change},
};

/// Removes a billing profile that no location uses.
pub async fn delete_billing_profile(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<()> {
    actor.require(projects::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_billing_profile(&mut tx, actor, id).await?;
    let is_only_one = db::billing_profiles::list(&mut tx, before.project_id)
        .await?
        .len()
        == 1;
    if before.rules.is_default && !is_only_one {
        return Err(DomainError::Conflict(
            "Make another billing profile the default one first.".to_owned(),
        )
        .into());
    }
    db::billing_profiles::delete(&mut tx, id)
        .await
        .map_err(|error| {
            explain_constraints(
                error,
                [
                    (
                        "locations_billing_profile_fkey",
                        DomainError::Conflict(
                            "Locations still use this billing profile. Choose another one for them first."
                                .to_owned(),
                        ),
                    ),
                    (
                        "invoices_billing_profile_fkey",
                        DomainError::Conflict(
                            "This billing profile is on an invoice, so it has to stay.".to_owned(),
                        ),
                    ),
                ],
            )
        })?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Project, before.project_id),
        ChangeAction::Updated,
        Changes::between(Some(&before), None)
            .labelled(&format!("Billing profile {}", before.legal_name)),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
