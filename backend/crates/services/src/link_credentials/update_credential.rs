//! Changing a login.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, EntityType},
    links::{Credential, CredentialInput},
};
use uuid::Uuid;

use super::shared::{changes_between, load_credential, store_password};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores a changed login.
///
/// Turning a router login into a Wi-Fi login would hand its password to everyone
/// who may see Wi-Fi passwords. So the kind can only change together with the
/// password, or by someone who can see the password anyway.
pub async fn update_credential(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: CredentialInput,
) -> ServiceResult<Credential> {
    actor.require(links::EDIT)?;
    let input = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_credential(&mut tx, actor, id).await?;
    if before.kind != input.kind && before.has_password && input.password.is_none() {
        actor.require(before.kind.reveal_permission())?;
    }
    db::link_credentials::update(&mut tx, id, &input).await?;
    let is_password_changed = store_password(&mut tx, ctx, actor, id, &input).await?;
    let after = load_credential(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, before.link_id),
        ChangeAction::Updated,
        changes_between(Some(&before), Some(&after), is_password_changed),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
