//! Removing a login.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, EntityType},
};
use uuid::Uuid;

use super::shared::{changes_between, load_credential};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Removes a login with its current and earlier passwords.
pub async fn delete_credential(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(links::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_credential(&mut tx, actor, id).await?;
    db::link_credentials::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, before.link_id),
        ChangeAction::Updated,
        changes_between(Some(&before), None, false),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
