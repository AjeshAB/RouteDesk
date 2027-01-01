//! Removing a file.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes},
};
use uuid::Uuid;

use super::shared::{history_for, load_file};
use crate::{
    AppContext, ServiceResult,
    shared::{OwnerAccess, record_change},
};

/// Removes a file. Its content leaves the storage a few minutes later, see
/// [`remove_leftovers`](super::remove_leftovers).
pub async fn delete_file(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    let mut tx = ctx.pool.begin().await?;
    let (before, owner) = load_file(&mut tx, actor, id, OwnerAccess::Edit).await?;
    db::files::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        history_for(owner, [before.audience]),
        ChangeAction::Updated,
        Changes::between(Some(&before), None).labelled(&format!("File {}", before.name)),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
