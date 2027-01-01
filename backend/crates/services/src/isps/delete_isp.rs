//! Removing an ISP.

use domain::{
    access::{Actor, catalogue::isps},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_isp;
use crate::{
    AppContext, ServiceResult,
    shared::{explain_constraints, record_change},
};

/// Removes an ISP that nothing depends on.
pub async fn delete_isp(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(isps::DELETE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_isp(&mut tx, id).await?;
    db::isps::delete(&mut tx, id).await.map_err(|error| {
        explain_constraints(
            error,
            [
                (
                    "links_isp_fkey",
                    DomainError::Conflict(
                        "Links still use this ISP. Switch it off instead.".to_owned(),
                    ),
                ),
                (
                    "isp_payments_isp_fkey",
                    DomainError::Conflict(
                        "This ISP was paid before. Switch it off instead.".to_owned(),
                    ),
                ),
            ],
        )
    })?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Isp, id),
        ChangeAction::Deleted,
        Changes::between(Some(&before), None),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
