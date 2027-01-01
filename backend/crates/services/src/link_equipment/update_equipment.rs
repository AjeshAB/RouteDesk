//! Changing a device.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, Changes, EntityType},
    links::{Equipment, EquipmentInput},
};
use uuid::Uuid;

use super::shared::{check_input, load_equipment};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores a changed device.
pub async fn update_equipment(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: EquipmentInput,
) -> ServiceResult<Equipment> {
    actor.require(links::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_equipment(&mut tx, actor, id).await?;
    let input = check_input(&mut tx, input).await?;
    db::equipment::update(&mut tx, id, &input).await?;
    let after = load_equipment(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, before.link_id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)).labelled(&before.type_name),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
