//! Adding a contact.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes},
    contacts::{Contact, ContactInput},
    shared::{DomainError, RecordOwner, RecordOwnerKind},
};
use uuid::Uuid;

use crate::{
    AppContext, ServiceResult,
    shared::{OwnerAccess, history_of, record_change, require_owner},
};

/// Adds a contact to a record.
pub async fn create_contact(
    ctx: &AppContext,
    actor: &Actor,
    owner: RecordOwner,
    input: ContactInput,
) -> ServiceResult<Contact> {
    if owner.kind == RecordOwnerKind::Ticket {
        return Err(DomainError::Conflict(
            "A ticket has no contacts of its own. Add the person to its location instead."
                .to_owned(),
        )
        .into());
    }
    let mut tx = ctx.pool.begin().await?;
    require_owner(&mut tx, actor, owner, OwnerAccess::Edit).await?;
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
