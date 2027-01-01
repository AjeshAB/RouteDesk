//! Adding a login to a link.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, EntityType},
    links::{Credential, CredentialInput},
};
use uuid::Uuid;

use super::shared::{changes_between, load_credential, store_password};
use crate::{AppContext, ServiceResult, links::load_link, shared::record_change};

/// Adds a login to a link.
pub async fn create_credential(
    ctx: &AppContext,
    actor: &Actor,
    link_id: Uuid,
    input: CredentialInput,
) -> ServiceResult<Credential> {
    actor.require(links::EDIT)?;
    let input = input.checked()?;
    let mut tx = ctx.pool.begin().await?;
    load_link(&mut tx, actor, link_id).await?;
    let id = Uuid::now_v7();
    db::link_credentials::insert(&mut tx, id, link_id, &input).await?;
    store_password(&mut tx, ctx, actor, id, &input).await?;
    let created = load_credential(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, link_id),
        ChangeAction::Updated,
        changes_between(None, Some(&created), false),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
