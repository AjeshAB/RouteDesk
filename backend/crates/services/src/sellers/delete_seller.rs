//! Removing one of our registrations.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_seller;
use crate::{
    AppContext, ServiceResult,
    shared::{explain_constraints, record_change},
};

/// Removes a seller that nothing refers to.
pub async fn delete_seller(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(settings::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_seller(&mut tx, id).await?;
    if before.details.is_default && db::sellers::list(&mut tx).await?.len() > 1 {
        return Err(DomainError::Conflict(
            "Make another company the default one first.".to_owned(),
        )
        .into());
    }
    db::sellers::delete(&mut tx, id).await.map_err(|error| {
        let has_invoices =
            || DomainError::Conflict("Invoices name this company, so it has to stay.".to_owned());
        explain_constraints(
            error,
            [
                ("invoices_seller_fkey", has_invoices()),
                ("number_series_seller_id_fkey", has_invoices()),
                (
                    "billing_profiles_seller_fkey",
                    DomainError::Conflict(
                        "Billing profiles still use this company. Choose another one there first."
                            .to_owned(),
                    ),
                ),
            ],
        )
    })?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Seller, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
