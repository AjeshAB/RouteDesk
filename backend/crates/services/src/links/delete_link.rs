//! Removing a link.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, Changes, EntityType},
};
use uuid::Uuid;

use super::shared::load_link;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a link that was entered by mistake, with its equipment, logins and
/// contacts. A link that has ended should be terminated instead, which keeps its
/// records.
pub async fn delete_link(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(links::DELETE)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_link(&mut tx, actor, id).await?;
    db::links::delete(&mut tx, id).await?;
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
