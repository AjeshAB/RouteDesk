//! Adding a choice to a list.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    lists::{ListKey, ListOption, ListOptionInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::explain_label_taken;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a choice to a list.
pub async fn create_list_option(
    ctx: &AppContext,
    actor: &Actor,
    list: ListKey,
    input: ListOptionInput,
) -> ServiceResult<ListOption> {
    actor.require(settings::EDIT)?;
    let input = input.checked(list)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    db::lists::insert(&mut tx, id, list, &input)
        .await
        .map_err(explain_label_taken)?;
    let created = db::lists::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The choice"))?;
    record_change(
        &mut tx,
        actor,
        (EntityType::ListOption, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
