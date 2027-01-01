//! Changing a contact.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes},
    contacts::{Contact, ContactInput},
};
use uuid::Uuid;

use super::shared::load_editable_contact;
use crate::{
    AppContext, ServiceResult,
    shared::{history_of, record_change},
};

/// Stores a changed contact.
pub async fn update_contact(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: ContactInput,
) -> ServiceResult<Contact> {
    let mut tx = ctx.pool.begin().await?;
    let (before, owner) = load_editable_contact(&mut tx, actor, id).await?;
    let input = input.checked()?;
    db::contacts::update(&mut tx, id, &input).await?;
    let (after, _) = load_editable_contact(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        history_of(owner),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)).labelled(&format!("Contact {}", before.name)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
