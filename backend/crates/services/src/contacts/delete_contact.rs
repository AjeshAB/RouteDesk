//! Removing a contact.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes},
};
use uuid::Uuid;

use super::shared::load_editable_contact;
use crate::{
    AppContext, ServiceResult,
    shared::{history_of, record_change},
};

/// Removes a contact.
pub async fn delete_contact(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    let mut tx = ctx.pool.begin().await?;
    let (before, owner) = load_editable_contact(&mut tx, actor, id).await?;
    db::contacts::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        history_of(owner),
        ChangeAction::Updated,
        Changes::between(Some(&before), None).labelled(&format!("Contact {}", before.name)),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
