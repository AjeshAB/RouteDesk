//! Changing what is said about a file.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes},
    files::{FileAudience, FileInput, StoredFile},
    lists::ListKey,
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{history_for, load_file};
use crate::{
    AppContext, ServiceResult,
    shared::{OwnerAccess, load_choice, record_change},
};

/// Stores a changed name, type, audience or note. The content never changes.
pub async fn update_file(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: FileInput,
) -> ServiceResult<StoredFile> {
    let mut tx = ctx.pool.begin().await?;
    let (before, owner) = load_file(&mut tx, actor, id, OwnerAccess::Edit).await?;
    let mut input = input.checked(before.format)?;
    if owner.kind.is_internal() {
        // What we pay is never shown to customers, whatever was asked for.
        input.audience = FileAudience::Staff;
    }
    load_choice(&mut tx, "type_id", ListKey::FileType, input.type_id).await?;
    db::files::update(&mut tx, id, &input).await?;
    let (after, _) = db::files::find(&mut tx, id)
        .await?
        .ok_or(DomainError::NotFound("The file"))?;
    record_change(
        &mut tx,
        actor,
        history_for(owner, [before.audience, after.audience]),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)).labelled(&format!("File {}", before.name)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
