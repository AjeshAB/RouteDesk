//! Changing a choice in a list.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    lists::{ListOption, ListOptionInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::explain_label_taken;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Renames, moves or switches off a choice. Records that use it follow a new
/// name, and keep a choice that is switched off.
pub async fn update_list_option(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: ListOptionInput,
) -> ServiceResult<ListOption> {
    actor.require(settings::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = db::lists::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The choice"))?;
    let input = input.checked(before.list)?;
    db::lists::update(&mut tx, id, &input)
        .await
        .map_err(explain_label_taken)?;
    let after = db::lists::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The choice"))?;
    record_change(
        &mut tx,
        actor,
        (EntityType::ListOption, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
