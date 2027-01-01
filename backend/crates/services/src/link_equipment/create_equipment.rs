//! Adding a device to a link.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, Changes, EntityType},
    links::{Equipment, EquipmentInput},
};
use uuid::Uuid;

use super::shared::{check_input, load_equipment};
use crate::{AppContext, ServiceResult, links::load_link, shared::record_change};

/// Adds a device to a link.
pub async fn create_equipment(
    ctx: &AppContext,
    actor: &Actor,
    link_id: Uuid,
    input: EquipmentInput,
) -> ServiceResult<Equipment> {
    actor.require(links::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    load_link(&mut tx, actor, link_id).await?;
    let input = check_input(&mut tx, input).await?;
    let id = Uuid::now_v7();
    db::equipment::insert(&mut tx, id, link_id, &input).await?;
    let created = load_equipment(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, link_id),
        ChangeAction::Updated,
        Changes::between(None, Some(&created)).labelled(&created.type_name),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
