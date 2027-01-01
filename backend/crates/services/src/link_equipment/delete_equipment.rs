//! Removing a device.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, Changes, EntityType},
};
use uuid::Uuid;

use super::shared::load_equipment;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a device that was entered by mistake. For one that was sent back,
/// fill in the day it was returned.
pub async fn delete_equipment(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(links::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_equipment(&mut tx, actor, id).await?;
    db::equipment::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, before.link_id),
        ChangeAction::Updated,
        Changes::between(Some(&before), None).labelled(&before.type_name),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
