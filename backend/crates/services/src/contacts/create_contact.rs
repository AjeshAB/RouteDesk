//! Adding a contact.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes},
    contacts::{Contact, ContactInput, ContactOwner},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{Access, history_of, require_owner};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a contact to a record.
pub async fn create_contact(
    ctx: &AppContext,
    actor: &Actor,
    owner: ContactOwner,
    input: ContactInput,
) -> ServiceResult<Contact> {
    let mut tx = ctx.pool.begin().await?;
    require_owner(&mut tx, actor, owner, Access::Edit).await?;
    let input = input.checked()?;
    let id = Uuid::now_v7();
    db::contacts::insert(&mut tx, id, owner, &input).await?;
    let (created, _) = db::contacts::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The contact"))?;
    record_change(
        &mut tx,
        actor,
        history_of(owner),
        ChangeAction::Updated,
        Changes::between(None, Some(&created)).labelled(&format!("Contact {}", created.name)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
